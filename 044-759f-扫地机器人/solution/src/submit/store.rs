use ql044::Grid;
use serde::{Deserialize, Serialize};
use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, String>;

#[derive(Deserialize, Serialize, Eq, PartialEq, Debug)]
pub struct Map {
    pub level: usize,
    pub x: usize,
    pub y: usize,
    pub map: String,
}

impl Map {
    pub fn validate(&self) -> Result<()> {
        if self.level >= 1000
            || self.x == 0
            || self.y == 0
            || self.x.checked_mul(self.y) != Some(self.map.len())
            || !self.map.bytes().all(|b| matches!(b, b'0' | b'1'))
        {
            return Err("invalid level, map dimensions or tiles".into());
        }
        Ok(())
    }

    fn verify(&self, answer: &str) -> Result<()> {
        Grid::parse(&format!("x={}&y={}&map={}", self.x, self.y, self.map))?
            .verify_answer(answer)?;
        Ok(())
    }
}

pub struct Store {
    pub run: PathBuf,
    archive: PathBuf,
    accepted: PathBuf,
    _run_lock: fs::File,
    _ledger_lock: fs::File,
}

fn optional(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn atomic_write(path: &Path, data: &[u8]) -> Result<()> {
    let name = path
        .file_name()
        .ok_or("missing file name")?
        .to_string_lossy();
    let tmp = path.with_file_name(format!(".{name}.{}.tmp", std::process::id()));
    fs::write(&tmp, data)
        .and_then(|()| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
}

fn ledger_answer(text: &str, level: usize) -> Result<Option<&str>> {
    let prefix = format!("level={level}&");
    let mut hits = text.lines().filter_map(|line| line.strip_prefix(&prefix));
    let result = hits.next();
    if hits.next().is_some() {
        return Err(format!("duplicate accepted records for level {level}"));
    }
    Ok(result)
}

fn submission_lock(path: &Path) -> Result<fs::File> {
    let file = fs::File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|e| e.to_string())?;
    file.try_lock()
        .map_err(|e| format!("cannot acquire {}: {e}", path.display()))?;
    Ok(file)
}

impl Store {
    pub fn new(run: PathBuf, archive: PathBuf, accepted: PathBuf) -> Result<Self> {
        for dir in [&archive, &run.join("receipts"), &run.join("pending")] {
            fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let parent = accepted
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let name = accepted.file_name().ok_or("missing ledger filename")?;
        let accepted = if accepted.exists() {
            accepted.canonicalize().map_err(|e| e.to_string())?
        } else {
            parent.canonicalize().map_err(|e| e.to_string())?.join(name)
        };
        // The ledger itself is atomically replaced. Keep the lock inode stable
        // in an ignored sidecar, shared even by clients using different runs.
        let mut sidecar = accepted.as_os_str().to_os_string();
        sidecar.push(".submit.pid.lock");
        let run_lock = submission_lock(&run.join("submit.lock"))?;
        let ledger_lock = submission_lock(Path::new(&sidecar))?;
        let store = Self {
            run,
            archive,
            accepted,
            _run_lock: run_lock,
            _ledger_lock: ledger_lock,
        };
        // A confirmed receipt may have reached disk just before an interruption.
        for file in fs::read_dir(store.run.join("receipts")).map_err(|e| e.to_string())? {
            let path = file.map_err(|e| e.to_string())?.path();
            if path.extension().is_some_and(|x| x == "txt") {
                let level = path
                    .file_stem()
                    .and_then(|n| n.to_str())
                    .and_then(|s| s.parse().ok())
                    .ok_or("invalid receipt name")?;
                let record = fs::read_to_string(&path).map_err(|e| e.to_string())?;
                let answer = ledger_answer(&record, level)?.ok_or("invalid confirmed receipt")?;
                store.merge_receipt(level, answer)?;
            }
        }
        Ok(store)
    }

    pub fn finished(&self, last: usize) -> bool {
        self.receipt(last).is_file()
    }

    pub fn archive(&self, map: &Map) -> Result<PathBuf> {
        map.validate()?;
        let path = self.archive.join(format!("{:03}.json", map.level));
        if let Some(saved) = optional(&path)? {
            if serde_json::from_str::<Map>(&saved).map_err(|_| "invalid archived map")? != *map {
                return Err(format!("different archived map for level {}", map.level));
            }
        } else {
            let mut bytes = serde_json::to_vec(map).map_err(|e| e.to_string())?;
            bytes.push(b'\n');
            atomic_write(&path, &bytes)?;
        }
        Ok(path)
    }

    pub fn load(&self, level: usize) -> Result<Map> {
        let path = self.archive.join(format!("{level:03}.json"));
        let file = fs::File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let map: Map = serde_json::from_reader(io::BufReader::new(file))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        map.validate()?;
        if map.level != level {
            return Err(format!("incorrect level in {}", path.display()));
        }
        Ok(map)
    }

    pub fn cached(&self, map: &Map) -> Result<(String, Option<String>)> {
        let dir = self.run.join("by-level").join(map.level.to_string());
        // result.tsv is atomically published after the batch verifier succeeds.
        if !dir
            .join("result.tsv")
            .try_exists()
            .map_err(|e| e.to_string())?
        {
            return Ok(("not_ready".into(), None));
        }
        let input = fs::read_to_string(dir.join("input.txt")).map_err(|e| e.to_string())?;
        if input
            != format!(
                "level={}&x={}&y={}&map={}\n",
                map.level, map.x, map.y, map.map
            )
        {
            return Err(format!(
                "cached solver input differs from archived level {}",
                map.level
            ));
        }
        self.read_result(map, &dir, true)
    }

    pub fn solve(&self, map: &Map, file: &Path, window: usize) -> Result<(String, Option<String>)> {
        let dir = self.run.join("by-level");
        let batch = env::current_exe()
            .map_err(|e| e.to_string())?
            .with_file_name(format!("ql044-batch{}", env::consts::EXE_SUFFIX));
        let mut cmd = Command::new(batch);
        cmd.arg("--window")
            .arg(window.to_string())
            .arg("--out")
            .arg(&dir);
        let solver = self.run.join("solver");
        if solver.is_file() {
            cmd.arg("--solver").arg(solver);
        }
        let exit = cmd
            .arg(file)
            .status()
            .map_err(|e| format!("failed to start ql044-batch: {e}"))?;
        let level_dir = dir.join(map.level.to_string());
        self.read_result(map, &level_dir, exit.success())
    }

    fn read_result(
        &self,
        map: &Map,
        level_dir: &Path,
        successful_exit: bool,
    ) -> Result<(String, Option<String>)> {
        let row = fs::read_to_string(level_dir.join("result.tsv")).map_err(|e| e.to_string())?;
        let (status, ms) = row
            .trim_end()
            .split_once('\t')
            .ok_or("invalid batch result")?;
        let ms = ms
            .parse::<u128>()
            .map_err(|_| "invalid result elapsed time")?;
        if (matches!(status, "sat" | "unsat") && ms >= 30_000)
            || (status == "timeout" && ms < 30_000)
            || !matches!(status, "sat" | "unsat" | "timeout" | "error")
            || (!successful_exit && status != "error")
        {
            return Err("batch result or exit status invalid".into());
        }
        if status == "error" {
            return Err(format!(
                "local solver failed for level {}; see {}",
                map.level,
                level_dir.join("solver.log").display()
            ));
        }
        if status != "sat" {
            return Ok((status.to_owned(), None));
        }
        let local = fs::read_to_string(level_dir.join("answer.txt")).map_err(|e| e.to_string())?;
        let ledger = optional(&self.accepted)?.unwrap_or_default();
        let answer = ledger_answer(&ledger, map.level)?.unwrap_or(local.trim_end());
        map.verify(answer)?;
        Ok((status.to_owned(), Some(answer.to_owned())))
    }

    fn pending(&self, level: usize) -> PathBuf {
        self.run.join("pending").join(format!("{level:03}.txt"))
    }
    fn receipt(&self, level: usize) -> PathBuf {
        self.run.join("receipts").join(format!("{level:03}.txt"))
    }

    pub fn begin_post(&self, level: usize, answer: &str) -> Result<()> {
        if self.receipt(level).exists() {
            return Err(format!(
                "this run already has a confirmed receipt for level {level}"
            ));
        }
        if self.pending(level).exists() {
            return Err(format!(
                "unconfirmed previous POST for level {level}; check the judge before retrying"
            ));
        }
        atomic_write(
            &self.pending(level),
            format!("level={level}&{answer}\n").as_bytes(),
        )
    }

    pub fn confirm(&self, level: usize, answer: &str) -> Result<()> {
        let record = format!("level={level}&{answer}\n");
        if optional(&self.pending(level))?.as_deref() != Some(record.as_str()) {
            return Err("judge receipt differs from pending POST".into());
        }
        atomic_write(&self.receipt(level), record.as_bytes())?;
        self.merge_receipt(level, answer)
    }

    fn merge_receipt(&self, level: usize, answer: &str) -> Result<()> {
        let mut ledger = optional(&self.accepted)?.unwrap_or_default();
        match ledger_answer(&ledger, level)? {
            Some(existing) if existing != answer => {
                return Err(format!("conflicting accepted answer for level {level}"))
            }
            Some(_) => {}
            None => {
                if !ledger.is_empty() && !ledger.ends_with('\n') {
                    ledger.push('\n');
                }
                ledger.push_str(&format!("level={level}&{answer}\n"));
                atomic_write(&self.accepted, ledger.as_bytes())?;
            }
        }
        if self.pending(level).exists() {
            fs::remove_file(self.pending(level)).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_error_is_an_operational_failure_for_the_submitter() {
        let base = env::temp_dir().join(format!("ql044-native-error-test-{}", std::process::id()));
        let store = Store::new(base.join("run"), base.join("maps"), base.join("ledger")).unwrap();
        let map = Map {
            level: 4,
            x: 1,
            y: 1,
            map: "0".into(),
        };
        fs::write(base.join("result.tsv"), "error\t0\n").unwrap();
        assert!(store
            .read_result(&map, &base, false)
            .unwrap_err()
            .contains("solver failed for level 4"));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn cached_results_require_the_same_input_a_timely_answer_and_valid_replay() {
        let base = env::temp_dir().join(format!("ql150-cache-test-{}", std::process::id()));
        let store = Store::new(base.clone(), base.join("maps"), base.join("ledger")).unwrap();
        let map = Map {
            level: 4,
            x: 1,
            y: 2,
            map: "00".into(),
        };
        let dir = base.join("by-level/4");
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(store.cached(&map).unwrap(), ("not_ready".into(), None));
        fs::write(dir.join("input.txt"), "level=4&x=1&y=2&map=00\n").unwrap();
        fs::write(dir.join("result.tsv"), "timeout\t30002\n").unwrap();
        assert_eq!(store.cached(&map).unwrap(), ("timeout".into(), None));
        fs::write(dir.join("result.tsv"), "sat\t30001\n").unwrap();
        let route = "x=1&y=1&path=r";
        fs::write(dir.join("answer.txt"), route).unwrap();
        assert!(store.cached(&map).is_err());
        fs::write(dir.join("result.tsv"), "sat\t620\n").unwrap();
        assert_eq!(
            store.cached(&map).unwrap(),
            ("sat".into(), Some(route.into()))
        );
        fs::write(dir.join("answer.txt"), "x=1&y=1&path=").unwrap();
        assert!(store.cached(&map).is_err());
        fs::write(dir.join("input.txt"), "level=4&x=1&y=2&map=01\n").unwrap();
        assert!(store.cached(&map).unwrap_err().contains("differs"));
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn recovers_a_confirmed_receipt_without_promoting_an_unknown_post() {
        let base = env::temp_dir().join(format!("ql044-native-store-test-{}", std::process::id()));
        let run = base.join("run");
        let maps = base.join("maps");
        let ledger = base.join("accepted.txt");
        let open = || Store::new(run.clone(), maps.clone(), ledger.clone()).unwrap();
        let answer = "x=1&y=1&path=r";
        {
            let store = open();
            store.begin_post(3, answer).unwrap();
            assert!(store.begin_post(3, answer).is_err());
            assert!(store.confirm(3, "x=1&y=2&path=l").is_err());
            assert!(!ledger.exists());
            // The judge succeeded and its receipt reached disk before a crash.
            fs::write(store.receipt(3), format!("level=3&{answer}\n")).unwrap();
            store.begin_post(4, answer).unwrap();
        }
        {
            let store = open();
            assert_eq!(
                fs::read_to_string(&ledger).unwrap(),
                format!("level=3&{answer}\n")
            );
            assert!(!store.pending(3).exists());
            assert!(store.pending(4).exists());
            assert!(store.begin_post(3, answer).is_err());
            assert!(store.begin_post(4, answer).is_err());
            assert!(Store::new(run.clone(), maps.clone(), ledger.clone()).is_err());
            assert!(Store::new(base.join("other-run"), maps.clone(), ledger.clone()).is_err());
            store.confirm(4, answer).unwrap();
        }
        assert_eq!(fs::read_to_string(&ledger).unwrap().lines().count(), 2);
        fs::remove_dir_all(base).unwrap();
    }
}

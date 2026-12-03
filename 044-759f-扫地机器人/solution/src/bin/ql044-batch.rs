//! Run each map in an isolated solver process and publish its local verdict.
use ql044::Grid;
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    env,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Child, Command, ExitCode, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

const LIMIT: Duration = Duration::from_secs(30);
const USAGE: &str = "ql044-batch --out DIR [--solver PATH] [--backend minisat|batsat|cadical] [--full-backend minisat|batsat|cadical] [--window N] [--window-workers N] [--quadrants] MAP_OR_DIR ... (JSON, JSONL, or form TXT)";

struct Options {
    out: PathBuf,
    solver: PathBuf,
    backend: String,
    full_backend: Option<String>,
    window: usize,
    window_workers: usize,
    quadrants: bool,
}

#[derive(Deserialize)]
struct Map {
    level: usize,
    x: usize,
    y: usize,
    map: String,
}

fn parse_form(text: &str) -> Result<Map, String> {
    let mut fields = BTreeMap::new();
    for entry in text.trim().split('&') {
        let (key, value) = entry.split_once('=').ok_or("invalid form field")?;
        if fields.insert(key, value).is_some() {
            return Err(format!("duplicate field {key}"));
        }
    }
    let number = |key| -> Result<usize, String> {
        fields
            .get(key)
            .ok_or_else(|| format!("missing {key}"))?
            .parse()
            .map_err(|_| format!("invalid {key}"))
    };
    Ok(Map {
        level: number("level")?,
        x: number("x")?,
        y: number("y")?,
        map: fields.get("map").ok_or("missing map")?.to_string(),
    })
}

fn read_maps(path: &Path, maps: &mut BTreeMap<usize, String>) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut add = |item: Map| -> Result<(), String> {
        if item.x == 0
            || item.y == 0
            || item.x.checked_mul(item.y) != Some(item.map.len())
            || !item.map.bytes().all(|b| matches!(b, b'0' | b'1'))
        {
            return Err(format!(
                "invalid dimensions or tiles for level {}",
                item.level
            ));
        }
        let form = format!(
            "level={}&x={}&y={}&map={}\n",
            item.level, item.x, item.y, item.map
        );
        match maps.entry(item.level) {
            std::collections::btree_map::Entry::Occupied(old) if *old.get() != form => {
                Err(format!("conflicting inputs for level {}", item.level))
            }
            entry => {
                entry.or_insert(form);
                Ok(())
            }
        }
    };
    if text.trim_start().starts_with('{') {
        for item in serde_json::Deserializer::from_str(&text).into_iter::<Map>() {
            add(item.map_err(|e| e.to_string())?)?;
        }
        Ok(())
    } else {
        add(parse_form(&text)?)
    }
}

fn collect(inputs: Vec<PathBuf>) -> Result<BTreeMap<usize, String>, String> {
    let mut paths = Vec::new();
    for input in inputs {
        if input.is_dir() {
            for entry in fs::read_dir(&input).map_err(|e| format!("{}: {e}", input.display()))? {
                let file = entry.map_err(|e| e.to_string())?.path();
                if file.is_file()
                    && matches!(
                        file.extension().and_then(|v| v.to_str()),
                        Some("txt" | "json" | "jsonl")
                    )
                {
                    paths.push(file);
                }
            }
        } else {
            paths.push(input);
        }
    }
    paths.sort();
    let mut maps = BTreeMap::new();
    for path in paths {
        read_maps(&path, &mut maps).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    if maps.is_empty() {
        return Err("no input maps".into());
    }
    Ok(maps)
}

/// The deadline includes startup, preprocessing, SAT and replay. Never accept
/// a result observed at or after it. Sleeping is bounded by the time remaining.
fn wait_until(child: &mut Child, deadline: Instant) -> io::Result<Option<(ExitStatus, Instant)>> {
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            // The child may have exited between the poll and kill. wait() both
            // resolves that race and reaps a killed solver before the next map.
            let kill = child.kill();
            let status = child.wait();
            match status {
                Ok(_) => return Ok(None),
                Err(e) => return Err(kill.err().unwrap_or(e)),
            }
        }
        if let Some(status) = child.try_wait()? {
            let observed = Instant::now();
            return Ok((observed < deadline).then_some((status, observed)));
        }
        // Do not sleep through a just-in-time exit in the final millisecond.
        let sleep = remaining
            .saturating_sub(Duration::from_millis(1))
            .min(Duration::from_millis(2));
        if sleep.is_zero() {
            thread::yield_now();
        } else {
            thread::sleep(sleep);
        }
    }
}

// The controlled native solver and verifier inherit a real-time alarm and a
// reference to the per-level lock across exec. If their parent exits, the
// kernel still terminates them and holds off a replacement until they exit.
// An arbitrary external executable that resets SIGALRM can disable this backup.
#[cfg(unix)]
fn child_watchdog(command: &mut Command, budget: Duration, lock: &File) {
    use std::os::{fd::AsRawFd, unix::process::CommandExt};
    let lock_fd = lock.as_raw_fd();
    let micros = budget.as_nanos().div_ceil(1000).max(1);
    let timer = libc::itimerval {
        it_interval: libc::timeval {
            tv_sec: 0,
            tv_usec: 0,
        },
        it_value: libc::timeval {
            tv_sec: (micros / 1_000_000) as _,
            tv_usec: (micros % 1_000_000) as _,
        },
    };
    // These signal, timer and descriptor operations are async-signal-safe.
    // Only the child's descriptor table is changed.
    unsafe {
        command.pre_exec(move || {
            let mut alarms: libc::sigset_t = std::mem::zeroed();
            if libc::signal(libc::SIGALRM, libc::SIG_DFL) == libc::SIG_ERR
                || libc::sigemptyset(&mut alarms) != 0
                || libc::sigaddset(&mut alarms, libc::SIGALRM) != 0
                || libc::sigprocmask(libc::SIG_UNBLOCK, &alarms, std::ptr::null_mut()) != 0
                || libc::fcntl(lock_fd, libc::F_SETFD, 0) == -1
                || libc::setitimer(libc::ITIMER_REAL, &timer, std::ptr::null_mut()) == -1
            {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

fn run_stage(
    command: &mut Command,
    deadline: Instant,
    _lock: &File,
) -> io::Result<Option<(ExitStatus, Instant)>> {
    let budget = deadline.saturating_duration_since(Instant::now());
    if budget.is_zero() {
        return Ok(None);
    }
    #[cfg(unix)]
    child_watchdog(command, budget, _lock);
    let mut child = command.spawn()?;
    let result = wait_until(&mut child, deadline);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

const UNSAT_EXIT: u8 = 3;

fn verify_output(dir: &Path) -> io::Result<ExitCode> {
    let output = fs::read_to_string(dir.join("stdout.txt"))?;
    let answer = output.trim();
    if answer == "UNSAT" {
        return Ok(ExitCode::from(UNSAT_EXIT));
    }
    let input = fs::read_to_string(dir.join("input.txt"))?;
    Grid::parse(&input)
        .and_then(|grid| grid.verify_answer(answer))
        .map_err(io::Error::other)?;
    fs::write(dir.join("verified.tmp"), format!("{answer}\n"))?;
    Ok(ExitCode::SUCCESS)
}

fn run_child(
    opts: &Options,
    dir: &Path,
    lock: &File,
    log: &mut File,
) -> io::Result<(&'static str, Duration)> {
    let mut command = Command::new(&opts.solver);
    command.args([
        "--backend",
        &opts.backend,
        "--window",
        &opts.window.to_string(),
    ]);
    // Older external solvers accept only --backend. Preserve their invocation
    // when no separate full-map backend was requested.
    if let Some(backend) = &opts.full_backend {
        command.args(["--full-backend", backend]);
    }
    if opts.window_workers != 1 {
        command
            .arg("--window-workers")
            .arg(opts.window_workers.to_string());
    }
    if opts.quadrants {
        command.arg("--quadrants");
    }
    command
        .arg(dir.join("input.txt"))
        .stdin(Stdio::null())
        .stdout(File::create(dir.join("stdout.txt"))?)
        .stderr(log.try_clone()?);

    // Reading solver output and checking every slide run in a second bounded
    // process. Both stages share the deadline, even when --solver is external.
    let mut verifier = Command::new(env::current_exe()?);
    verifier
        .arg("--verify-output")
        .arg(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(log.try_clone()?);
    let start = Instant::now();
    let deadline = start + LIMIT;
    for (stage, cmd) in [("solve", &mut command), ("replay", &mut verifier)] {
        let (exit, observed) = match run_stage(cmd, deadline, lock) {
            Ok(Some(done)) => done,
            Ok(None) => return Ok(("timeout", start.elapsed())),
            Err(e) => {
                writeln!(log, "{stage} failed: {e}")?;
                return Ok(("error", start.elapsed()));
            }
        };
        let elapsed = observed.duration_since(start);
        if stage == "replay" && exit.code() == Some(UNSAT_EXIT.into()) {
            return Ok(("unsat", elapsed));
        }
        if !exit.success() {
            writeln!(log, "{stage} exited with {exit}")?;
            return Ok(("error", elapsed));
        }
        if stage == "replay" {
            fs::rename(dir.join("verified.tmp"), dir.join("answer.txt"))?;
            return Ok(("sat", elapsed));
        }
    }
    unreachable!()
}

fn run_level(opts: &Options, level: usize, form: &str) -> io::Result<String> {
    let dir = opts.out.join(level.to_string());
    fs::create_dir_all(&dir)?;
    // Cross-process lock is released by the OS if the runner exits.
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(".lock"))?;
    lock.lock()?;
    let input = dir.join("input.txt");
    let result = dir.join("result.tsv");
    if input.exists() && fs::read_to_string(&input)? != form {
        return Err(io::Error::other(
            "existing level has a different map; use a fresh output directory",
        ));
    }
    let grid_transform = env::var("QLCODER_GRID_TRANSFORM").unwrap_or_else(|_| "identity".into());
    let endpoint_window = env::var("QLCODER_ENDPOINT_WINDOW").unwrap_or_else(|_| "off".into());
    let mut extra_window = env::var("QLCODER_EXTRA_WINDOW").unwrap_or_else(|_| "0".into());
    if let Ok(width) = extra_window.parse::<usize>() {
        extra_window = width.to_string();
    }
    let default_feedback = if endpoint_window == "off" && extra_window == "0" {
        "0"
    } else {
        "1"
    };
    let window_feedback =
        env::var("QLCODER_WINDOW_FEEDBACK").unwrap_or_else(|_| default_feedback.into());
    let settings = format!(
            "solver={}\nbackend={}\nfull_backend={}\ngrid_transform={grid_transform}\nwindow={}\nwindow_workers={}\nendpoint_window={endpoint_window}\nextra_window={extra_window}\nwindow_feedback={window_feedback}\nquadrants={}\nlimit_ms={}\n",
            opts.solver.display(),
            opts.backend,
            opts.full_backend.as_deref().unwrap_or(&opts.backend),
            opts.window,
            opts.window_workers,
            opts.quadrants,
            LIMIT.as_millis()
        );
    if result.exists() {
        let saved = fs::read_to_string(&result)?;
        let (status, ms) = saved
            .trim_end()
            .split_once('\t')
            .ok_or_else(|| io::Error::other("invalid saved result"))?;
        let ms = ms.parse::<u128>().map_err(io::Error::other)?;
        if !matches!(status, "sat" | "unsat" | "timeout" | "error")
            || !input.exists()
            || (matches!(status, "sat" | "unsat") && ms >= LIMIT.as_millis())
            || (status == "timeout" && ms < LIMIT.as_millis())
        {
            return Err(io::Error::other("incomplete or invalid saved result"));
        }
        let verified = if status == "sat" {
            match fs::read_to_string(dir.join("answer.txt")) {
                Ok(answer) => Grid::parse(form)
                    .and_then(|grid| grid.verify_answer(answer.trim()))
                    .is_ok(),
                Err(e) if e.kind() == io::ErrorKind::NotFound => false,
                Err(e) => return Err(e),
            }
        } else {
            status != "error"
        };
        if verified {
            // A resume skips completed timeouts as well as SAT and UNSAT. Old
            // settings files recorded a single backend for both stages.
            if let Ok(previous) = fs::read_to_string(dir.join("settings.txt")) {
                let mut fields: BTreeMap<_, _> = previous
                    .lines()
                    .filter_map(|line| line.split_once('='))
                    .collect();
                if let Some(&backend) = fields.get("backend") {
                    fields.entry("full_backend").or_insert(backend);
                }
                let old_log;
                if [
                    "grid_transform",
                    "endpoint_window",
                    "window_feedback",
                    "extra_window",
                ]
                .iter()
                .any(|key| !fields.contains_key(key))
                {
                    // Prototype runs logged these features before the runner
                    // recorded them in settings.txt.
                    old_log = fs::read_to_string(dir.join("solver.log")).unwrap_or_default();
                    let logged = |prefix: &str| {
                        old_log
                            .lines()
                            .find_map(|line| line.strip_prefix(prefix)?.split_whitespace().next())
                    };
                    fields
                        .entry("grid_transform")
                        .or_insert(logged("grid_transform=").unwrap_or("identity"));
                    fields
                        .entry("endpoint_window")
                        .or_insert(logged("endpoint_window=").unwrap_or("off"));
                    fields
                        .entry("extra_window")
                        .or_insert(logged("extra_window=").unwrap_or("0"));
                    let seeded =
                        logged("tile_seeded=").is_some() || logged("overlap_fixed=").is_some();
                    fields
                        .entry("window_feedback")
                        .or_insert(if seeded { "1" } else { "0" });
                }
                if fields.get("window_feedback") == Some(&"auto") {
                    let default = if fields.get("endpoint_window") == Some(&"off") {
                        "0"
                    } else {
                        "1"
                    };
                    fields.insert("window_feedback", default);
                }
                let mut changed = Vec::new();
                for (key, value) in settings.lines().filter_map(|line| line.split_once('=')) {
                    if let Some(&old) = fields.get(key) {
                        if value != old {
                            changed.push(format!("{key}={old}"));
                        }
                    }
                }
                if !changed.is_empty() {
                    eprintln!("level {level}: reusing cached {status} ({}); use a fresh output directory to rerun", changed.join(", "));
                }
            }
            return Ok(saved);
        }
        // Leave the last failed attempt available for inspection during retry.
        fs::rename(&result, dir.join("previous-result.tsv"))?;
        if dir.join("solver.log").exists() {
            fs::copy(dir.join("solver.log"), dir.join("previous-solver.log"))?;
        }
    }
    if dir.join("answer.txt").exists() {
        fs::remove_file(dir.join("answer.txt"))?;
    }
    fs::write(dir.join("input.tmp"), form)?;
    fs::rename(dir.join("input.tmp"), &input)?;
    fs::write(dir.join("settings.txt"), settings)?;
    let mut log = File::create(dir.join("solver.log"))?;
    let (status, elapsed) = run_child(opts, &dir, &lock, &mut log)?;
    let row = format!("{status}\t{}\n", elapsed.as_millis());
    // Only this final rename makes a level available to a sender or a future run.
    fs::write(dir.join("result.tmp"), &row)?;
    fs::rename(dir.join("result.tmp"), &result)?;
    Ok(row)
}

fn run() -> Result<(), String> {
    let mut out = None;
    let mut solver = env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(format!("ql044{}", env::consts::EXE_SUFFIX));
    let mut backend = "minisat".to_owned();
    let mut full_backend = None;
    let mut window = 16;
    let mut window_workers = 1;
    let mut quadrants = false;
    let mut inputs = Vec::new();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
            "--solver" => solver = PathBuf::from(args.next().ok_or(USAGE)?),
            "--backend" | "--full-backend" => {
                let name = args.next().ok_or(USAGE)?;
                if !matches!(name.as_str(), "minisat" | "batsat" | "cadical") {
                    return Err(USAGE.into());
                }
                if arg == "--backend" {
                    backend = name;
                } else {
                    full_backend = Some(name);
                }
            }
            "--window" | "--window-workers" => {
                let value = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|&n| n > 0)
                    .ok_or(USAGE)?;
                if arg == "--window" {
                    window = value;
                } else {
                    window_workers = value;
                }
            }
            "--quadrants" => quadrants = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            unknown if unknown.starts_with('-') => return Err(USAGE.into()),
            _ => inputs.push(PathBuf::from(arg)),
        }
    }
    let opts = Options {
        out: out.ok_or(USAGE)?,
        solver,
        backend,
        full_backend,
        window,
        window_workers,
        quadrants,
    };
    let maps = collect(inputs)?;
    let mut errors = false;
    for (level, map) in maps {
        match run_level(&opts, level, &map) {
            Ok(row) => {
                print!("{level}\t{row}");
                errors |= row.starts_with("error\t");
            }
            Err(e) => {
                eprintln!("level {level}: {e}");
                errors = true;
            }
        }
    }
    if errors {
        Err("one or more level runs failed".into())
    } else {
        Ok(())
    }
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    if args.next().is_some_and(|arg| arg == "--verify-output") {
        let result = args
            .next()
            .filter(|_| args.next().is_none())
            .ok_or_else(|| io::Error::other("expected a single replay directory"))
            .and_then(|dir| verify_output(Path::new(&dir)));
        return result.unwrap_or_else(|e| {
            eprintln!("replay failed: {e}");
            ExitCode::FAILURE
        });
    }
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn watchdog_holds_level_lock_and_expires_even_without_a_supervisor() {
        use std::os::unix::process::ExitStatusExt;
        let path = env::temp_dir().join(format!("ql044-alarm-test-{}", std::process::id()));
        let lock = File::create(&path).unwrap();
        lock.lock().unwrap();
        let mut cmd = Command::new("/bin/sleep");
        cmd.arg("10");
        child_watchdog(&mut cmd, Duration::from_millis(100), &lock);
        let mut child = cmd.spawn().unwrap();
        drop(lock);
        let restarted = File::open(&path).unwrap();
        assert!(matches!(
            restarted.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        let status = child.wait().unwrap();
        assert_eq!(status.signal(), Some(libc::SIGALRM));
        restarted.try_lock().unwrap();
        fs::remove_file(path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn second_stage_only_gets_time_left_from_the_first() {
        let path =
            env::temp_dir().join(format!("ql044-shared-deadline-test-{}", std::process::id()));
        let lock = File::create(&path).unwrap();
        let deadline = Instant::now() + Duration::from_millis(400);
        let stage = || {
            let mut cmd = Command::new("/bin/sleep");
            cmd.arg("0.25");
            cmd
        };
        assert!(run_stage(&mut stage(), deadline, &lock)
            .unwrap()
            .unwrap()
            .0
            .success());
        assert!(run_stage(&mut stage(), deadline, &lock).unwrap().is_none());
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn completed_child_is_accepted_before_deadline() {
        let mut child = Command::new(env::current_exe().unwrap())
            .arg("--list")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let result = wait_until(&mut child, Instant::now() + Duration::from_secs(5)).unwrap();
        assert!(result.unwrap().0.success());
    }

    #[test]
    fn deadline_terminates_and_reaps_the_solver() {
        const CHILD: &str = "QL044_DEADLINE_TEST_CHILD";
        if env::var_os(CHILD).is_some() {
            thread::sleep(Duration::from_secs(60));
            return;
        }
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "tests::deadline_terminates_and_reaps_the_solver"])
            .env(CHILD, "1")
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let started = Instant::now();
        let budget = Duration::from_millis(40);
        assert!(wait_until(&mut child, started + budget).unwrap().is_none());
        assert!(started.elapsed() >= budget && started.elapsed() < Duration::from_secs(5));
        assert!(!child.wait().unwrap().success());
    }
}

//! Submit ordinary form requests using only the credentials supplied by the caller.
#[path = "../submit/html.rs"]
mod html;
#[path = "../submit/store.rs"]
mod store;

use reqwest::{
    blocking::{Client, Response},
    cookie::{CookieStore, Jar},
    header::{LOCATION, ORIGIN, REFERER},
    redirect, Url,
};
use std::{
    env, fs,
    io::Read,
    path::PathBuf,
    process::ExitCode,
    sync::Arc,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use store::Store;

const SITE: &str = "https://qlcoder.app";
#[derive(Clone, Copy, Eq, PartialEq)]
enum Task {
    Robot,
    Robot2,
}

impl Task {
    fn entry(self) -> &'static str {
        match self {
            Self::Robot => "https://qlcoder.app/train/autocr",
            Self::Robot2 => "https://qlcoder.app/train/autocr2",
        }
    }

    fn judge(self) -> &'static str {
        match self {
            Self::Robot => "https://qlcoder.app/train/crcheck",
            Self::Robot2 => "https://qlcoder.app/train/crcheck2",
        }
    }

    fn last(self) -> usize {
        match self {
            Self::Robot => 999,
            Self::Robot2 => 199,
        }
    }
}
const USAGE: &str = "ql044-submit RUN_DIR ARCHIVE_DIR ACCEPTED_TXT [--task 044|150] [--expect-level N] [--cookie-file PATH] [--count N] [--window N (044)]\nCookie sources: --cookie-file (Netscape jar or raw Cookie header), QLCODER_COOKIE_JAR, or QLCODER_COOKIE.";
type Result<T> = std::result::Result<T, String>;

fn cookie_jar(text: &str, task: Task) -> Result<Arc<Jar>> {
    let jar = Arc::new(Jar::default());
    let origin = Url::parse(task.entry()).expect("fixed judge URL");
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "clock before Unix epoch")?
        .as_secs();
    let add = |name: &str, value: &str, path: &str, age: Option<u64>| -> Result<()> {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
            || !value.bytes().all(|b| b.is_ascii_graphic() && b != b';')
            || !path.starts_with('/')
            || !path.bytes().all(|b| b.is_ascii_graphic() && b != b';')
        {
            return Err("invalid cookie field".into());
        }
        let mut cookie = format!("{name}={value}; Path={path}; Secure");
        if let Some(age) = age {
            cookie.push_str(&format!("; Max-Age={age}"));
        }
        jar.add_cookie_str(&cookie, &origin);
        Ok(())
    };
    let text = text.trim();
    if text
        .lines()
        .any(|s| s.contains('\t') || s.starts_with("# Netscape"))
    {
        for line in text.lines() {
            let line = line.strip_prefix("#HttpOnly_").unwrap_or(line);
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let cols: Vec<_> = line.split('\t').collect();
            if cols.len() != 7 {
                return Err("malformed Netscape cookie record".into());
            }
            if !cols[0]
                .trim_start_matches('.')
                .eq_ignore_ascii_case("qlcoder.app")
            {
                continue;
            }
            let expires: u64 = cols[4].parse().map_err(|_| "invalid cookie expiration")?;
            if expires != 0 && expires <= now {
                continue;
            }
            add(
                cols[5],
                cols[6],
                cols[2],
                (expires != 0).then(|| expires - now),
            )?;
        }
    } else {
        let text = if text
            .get(..7)
            .is_some_and(|s| s.eq_ignore_ascii_case("cookie:"))
        {
            text[7..].trim()
        } else {
            text
        };
        if text.contains(['\r', '\n']) {
            return Err("raw cookie must be a single header".into());
        }
        for item in text.split(';').map(str::trim).filter(|s| !s.is_empty()) {
            let (name, value) = item.split_once('=').ok_or("invalid raw Cookie header")?;
            add(name, value, "/", None)?;
        }
    }
    if jar.cookies(&origin).is_none() {
        return Err("no applicable cookies for the QLCoder submission page".into());
    }
    Ok(jar)
}

fn session(cookie_file: Option<PathBuf>, task: Task) -> Result<Client> {
    let env_file = env::var_os("QLCODER_COOKIE_JAR").map(PathBuf::from);
    let raw = env::var("QLCODER_COOKIE").ok();
    if usize::from(cookie_file.is_some())
        + usize::from(env_file.is_some())
        + usize::from(raw.is_some())
        != 1
    {
        return Err("provide exactly one cookie source: --cookie-file, QLCODER_COOKIE_JAR or QLCODER_COOKIE".into());
    }
    let text = if let Some(path) = cookie_file.or(env_file) {
        fs::read_to_string(path).map_err(|_| "cannot read the supplied cookie file")?
    } else {
        raw.expect("validated raw cookie source")
    };
    Client::builder()
        .cookie_provider(cookie_jar(&text, task)?)
        .https_only(true)
        .redirect(redirect::Policy::none())
        .retry(reqwest::retry::never())
        .timeout(Duration::from_secs(45))
        .build()
        .map_err(|_| "cannot initialize HTTPS client".into())
}

fn body(client: &Client, mut response: Response, task: Task) -> Result<String> {
    // Redirects after a POST may only become a same-site read of the current
    // level. Never replay a POST, or follow external or login redirects.
    for _ in 0..2 {
        if !response.status().is_redirection() {
            break;
        }
        let status = response.status().as_u16();
        let dest = response
            .headers()
            .get(LOCATION)
            .and_then(|v| v.to_str().ok())
            .and_then(|loc| response.url().join(loc).ok())
            .ok_or("invalid judge redirect")?;
        if dest.as_str() != task.entry() || !matches!(status, 301..=303) {
            return Err(
                "unexpected redirect; check that the supplied QLCoder session is signed in".into(),
            );
        }
        response = client
            .get(task.entry())
            .send()
            .map_err(|_| "redirect GET failed")?;
    }
    if !response.status().is_success() {
        return Err(format!(
            "judge returned HTTP {}",
            response.status().as_u16()
        ));
    }
    const MAX: usize = 12 * 1024 * 1024;
    let mut data = Vec::new();
    response
        .take(MAX as u64 + 1)
        .read_to_end(&mut data)
        .map_err(|_| "could not read the complete judge response")?;
    if data.len() > MAX {
        return Err("judge response exceeds the maximum page size".into());
    }
    String::from_utf8(data).map_err(|_| "invalid judge page encoding".into())
}

fn current(client: &Client, task: Task, store: &Store) -> Result<html::Page> {
    for attempt in 0..3 {
        let resp = client.get(task.entry()).send();
        match resp {
            Ok(resp) if !resp.status().is_server_error() || attempt == 2 => {
                return html::current(&body(client, resp, task)?, task, |level| store.load(level))
            }
            Err(_) if attempt == 2 => {
                return Err("GET of the QLCoder submission page failed".into())
            }
            _ => thread::sleep(Duration::from_millis(400 * (attempt + 1))),
        }
    }
    unreachable!()
}

fn run() -> Result<()> {
    let mut paths = Vec::new();
    let mut file = None;
    let mut count = 1000;
    let mut task = Task::Robot;
    let mut expected = None;
    let mut window_override = None;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("-h" | "--help") => {
                println!("{USAGE}");
                return Ok(());
            }
            Some("--cookie-file") => file = Some(args.next().ok_or(USAGE)?.into()),
            Some("--task") => {
                task = match args.next().as_deref().and_then(|s| s.to_str()) {
                    Some("044") => Task::Robot,
                    Some("150") => Task::Robot2,
                    _ => return Err(USAGE.into()),
                };
            }
            Some("--expect-level") => {
                expected = Some(
                    args.next()
                        .and_then(|s| s.to_str()?.parse::<usize>().ok())
                        .ok_or(USAGE)?,
                );
            }
            Some("--window") => {
                let size = args
                    .next()
                    .and_then(|n| n.to_str()?.parse::<usize>().ok())
                    .filter(|&n| n > 0)
                    .ok_or(USAGE)?;
                window_override = Some(size);
            }
            Some("--count") => {
                count = args
                    .next()
                    .and_then(|n| n.to_str()?.parse::<usize>().ok())
                    .filter(|&n| n > 0)
                    .ok_or(USAGE)?
            }
            Some(s) if s.starts_with('-') => return Err(USAGE.into()),
            _ => paths.push(PathBuf::from(arg)),
        }
    }
    let [out, archive, ledger] = paths.as_slice() else {
        return Err(USAGE.into());
    };
    if expected.is_some_and(|n| n > task.last())
        || (task == Task::Robot2 && window_override.is_some())
    {
        return Err(USAGE.into());
    }
    let store = Store::new(out.clone(), archive.clone(), ledger.clone())?;
    if store.finished(task.last()) {
        println!("level={} website=accepted (saved receipt)", task.last());
        return Ok(());
    }
    let client = session(file, task)?;
    for _ in 0..count {
        let page = current(&client, task, &store)?;
        let level = page.map.level;
        if let Some(wanted) = expected {
            if wanted != level {
                return Err(format!("expected level {wanted}, website has {level}"));
            }
        }
        let (status, answer) = match task {
            Task::Robot => {
                let path = store.archive(&page.map)?;
                let window = window_override.unwrap_or_else(|| {
                    let floor = page.map.map.bytes().filter(|&tile| tile == b'0').count();
                    if floor >= 15_000 {
                        16
                    } else {
                        8
                    }
                });
                store.solve(&page.map, &path, window)?
            }
            Task::Robot2 => store.cached(&page.map)?,
        };
        let Some(answer) = answer else {
            println!("level={level} local={status}; the judge requires this level before unlocking the next one");
            return Ok(());
        };
        let mut latest = current(&client, task, &store)?;
        if latest.map != page.map {
            return Err("website map changed during solving; no answer submitted".into());
        }
        for (key, value) in answer.split('&').filter_map(|s| s.split_once('=')) {
            latest.fields.insert(key.to_owned(), value.to_owned());
        }
        let request = client
            .post(task.judge())
            .header(ORIGIN, SITE)
            .header(REFERER, task.entry())
            .form(&latest.fields)
            .build()
            .map_err(|_| "cannot encode answer form")?;
        store.begin_post(level, &answer)?;
        // A transport failure can occur after the judge processed this POST.
        // Leave its pending record intact and never resend it automatically.
        let response = client.execute(request).map_err(|_| {
            format!("level {level}: POST outcome unknown; inspect the judge before retrying")
        })?;
        let html = body(&client, response, task)?;
        if !html::accepted(&html) {
            return Err(format!(
                "level {level}: no recognized success verdict; retained pending record"
            ));
        }
        store.confirm(level, &answer)?;
        println!("level={level} website=accepted");
        if level == task.last() {
            break;
        }
        expected = Some(level + 1);
    }
    Ok(())
}

fn main() -> ExitCode {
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
    #[test]
    fn cookie_sources_are_scoped_and_expiration_is_checked() {
        let site = Url::parse(Task::Robot.entry()).unwrap();
        let other = Url::parse("https://example.org/train/autocr").unwrap();
        let text="# Netscape HTTP Cookie File\n#HttpOnly_.qlcoder.app\tTRUE\t/\tTRUE\t0\tsession\tfixture\nexample.org\tFALSE\t/\tFALSE\t0\tother\tunused\nqlcoder.app\tFALSE\t/\tTRUE\t1\texpired\tstale";
        let jar = cookie_jar(text, Task::Robot).unwrap();
        assert_eq!(
            jar.cookies(&site).unwrap().to_str().unwrap(),
            "session=fixture"
        );
        assert!(jar.cookies(&other).is_none());
        assert!(cookie_jar("Cookie: session=one; xsrf=two", Task::Robot).is_ok());
        assert!(cookie_jar("name=x\nAnother: value", Task::Robot).is_err());
    }
}

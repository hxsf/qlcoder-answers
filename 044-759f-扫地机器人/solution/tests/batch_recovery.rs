//! Exercise the ordinary executable, including its independently timed replay worker.
#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

#[test]
fn retries_errors_and_rechecks_cached_sat_answers_on_the_map() {
    let dir = std::env::temp_dir().join(format!("ql044-batch-recovery-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let map = dir.join("map.json");
    let out = dir.join("out");
    fs::write(&map, r#"{"level":2,"x":1,"y":2,"map":"00"}"#).unwrap();
    let fake = dir.join("fake-solver");
    fs::write(&fake, "#!/bin/sh\nprintf 'x=1&y=1&path=\\n'\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let solve = |solver: &Path| {
        Command::new(env!("CARGO_BIN_EXE_ql044-batch"))
            .arg("--out")
            .arg(&out)
            .arg("--solver")
            .arg(solver)
            .arg(&map)
            .output()
            .unwrap()
    };
    let level = out.join("2");
    let result = || fs::read_to_string(level.join("result.tsv")).unwrap();
    assert!(!solve(&fake).status.success());
    assert!(result().starts_with("error\t"));
    assert!(!level.join("answer.txt").exists());

    let real = Path::new(env!("CARGO_BIN_EXE_ql044"));
    assert!(solve(real).status.success());
    assert!(result().starts_with("sat\t"));
    assert!(fs::read_to_string(level.join("previous-result.tsv"))
        .unwrap()
        .starts_with("error\t"));
    fs::write(level.join("answer.txt"), "x=1&y=1&path=\n").unwrap();
    assert!(solve(real).status.success());
    let answer = fs::read_to_string(level.join("answer.txt")).unwrap();
    assert!(answer.ends_with("path=r\n") || answer.ends_with("path=l\n"));
    // A verified cache hit succeeds even when no solver executable is available.
    assert!(solve(&dir.join("absent")).status.success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn restart_after_last_receipt_finishes_offline_and_recovers_ledger() {
    for (task, last) in [("044", 999), ("150", 199)] {
        let dir =
            std::env::temp_dir().join(format!("ql{task}-last-receipt-{}", std::process::id()));
        let run = dir.join("run");
        std::fs::create_dir_all(run.join("receipts")).unwrap();
        let row = format!("level={last}&x=1&y=1&path=r\n");
        std::fs::write(run.join(format!("receipts/{last:03}.txt")), &row).unwrap();
        let ledger = dir.join("accepted.txt");
        let invoke = || {
            Command::new(env!("CARGO_BIN_EXE_ql044-submit"))
                .arg(&run)
                .arg(dir.join("maps"))
                .arg(&ledger)
                .args(["--task", task])
                .env_remove("QLCODER_COOKIE")
                .env_remove("QLCODER_COOKIE_JAR")
                .output()
                .unwrap()
        };
        assert!(invoke().status.success());
        assert!(invoke().status.success());
        assert_eq!(std::fs::read_to_string(ledger).unwrap(), row);
        fs::remove_dir_all(dir).unwrap();
    }
}

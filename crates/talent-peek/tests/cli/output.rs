use std::fs;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::thread;
use std::time::Duration;

#[test]
fn the_match_is_printed_as_a_json_line_from_the_start() {
    let prefix = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .arg("--prefix")
        .arg(prefix.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(line, "{\"s\":\"idle\",\"p\":[]}\n");
}

/// Waits for `child` to exit, at most `seconds`.
fn exit(child: &mut Child, seconds: u64) -> ExitStatus {
    for _ in 0..seconds * 10 {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        thread::sleep(Duration::from_millis(100));
    }
    child.kill().unwrap();
    panic!("still running after {seconds} s");
}

#[test]
fn it_stops_once_nobody_reads_its_output() {
    let home = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .env("HOME", home.path())
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    assert_eq!(line, "{\"s\":\"idle\",\"p\":[]}\n");
    drop(out);

    // A match starts loading in the default prefix: its line has nowhere to go.
    let prefix = home.path().join("Games/umu/umu-default");
    let replay = prefix
        .join("drive_c/users/steamuser/AppData/Local/Temp/Heroes of the Storm/TempWriteReplayP1");
    fs::create_dir_all(&replay).unwrap();
    fs::write(replay.join("replay.server.battlelobby"), b"").unwrap();

    assert!(!exit(&mut child, 10).success());
    let mut log = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut log)
        .unwrap();
    assert!(
        log.contains(&format!("replay={}", replay.display())),
        "{log}"
    );
    assert!(log.contains("Broken pipe"), "{log}");
}

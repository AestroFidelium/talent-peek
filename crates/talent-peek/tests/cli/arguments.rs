use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn help_prints_the_usage() {
    for flag in ["--help", "-h"] {
        let output = run(&[flag]);
        assert!(output.status.success());
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .starts_with("usage: talent-peek")
        );
    }
}

#[test]
fn an_unknown_argument_is_refused_with_the_usage() {
    let output = run(&["--verbose"]);
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("unexpected argument \"--verbose\""),
        "{error}"
    );
    assert!(error.contains("usage: talent-peek"), "{error}");
}

#[test]
fn a_prefix_needs_a_path() {
    let output = run(&["--prefix"]);
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("--prefix needs a path"), "{error}");
}

#[test]
fn a_channel_goes_with_a_client_id() {
    for args in [
        &["--channel", "987654321"][..],
        &["--client-id", "abc123"][..],
    ] {
        let output = run(args);
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            error.contains("--channel and --client-id go together"),
            "{error}"
        );
    }
}

#[test]
fn malformed_twitch_ids_are_refused() {
    let cases = [
        (
            ["--channel", "me", "--client-id", "abc123"],
            "\"me\" is not a Twitch user id",
        ),
        (
            ["--channel", "987654321", "--client-id", "a-b"],
            "\"a-b\" is not a client id",
        ),
        (
            ["--channel", "987654321", "--client-id", ""],
            "\"\" is not a client id",
        ),
    ];
    for (args, expected) in cases {
        let output = run(&args);
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn every_value_is_required() {
    for flag in ["--channel", "--client-id"] {
        let output = run(&[flag]);
        assert!(!output.status.success());
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(error.contains(&format!("{flag} needs a")), "{error}");
    }
}

#[test]
fn a_twitch_id_must_be_text() {
    let output = Command::new(env!("CARGO_BIN_EXE_talent-peek"))
        .arg("--channel")
        .arg(OsStr::from_bytes(b"\xff"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(error.contains("is not text"), "{error}");
}

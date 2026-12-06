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

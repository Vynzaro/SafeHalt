use std::io::Write;
use std::process::{Command, Stdio};

fn safehalt(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_safehalt-next"))
        .args(args)
        .output()
        .expect("run test binary")
}

#[test]
fn version_identifies_the_separate_alpha() {
    let output = safehalt(&["--version"]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn example_configuration_is_valid() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/safehalt.conf");
    let output = safehalt(&["config", "validate", path]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("observation only"));
}

#[test]
fn simulation_is_explicitly_advisory() {
    let output = safehalt(&["test"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("no system changes"));
    assert!(text.contains("InsufficientEvidence"));
    assert!(text.contains("ThreatReportNeedsReview"));
}

#[test]
fn real_activation_is_not_exposed() {
    let output = safehalt(&["trigger"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn no_arguments_remain_non_interactive_for_scripts() {
    let output = safehalt(&[]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Usage:"));
    assert!(!text.contains("Select [1-6, Q]"));
}

#[test]
fn explicit_dashboard_supports_plain_input_and_quit() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_safehalt-next"))
        .arg("ui")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("run dashboard");
    child.stdin.take().unwrap().write_all(b"6\n\nq\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("ABOUT SAFEHALT"));
    assert!(text.contains(env!("CARGO_PKG_VERSION")));
    assert!(!text.contains('\x1b'));
}

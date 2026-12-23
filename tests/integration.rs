#[test]
fn fails_with_no_arguments() {
    assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .assert()
        .failure();
}

#[test]
fn verify_help() {
    assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .arg("--help")
        .assert()
        .success();
}

#[test]
fn verify_install_help() {
    assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .args(["install", "--help"])
        .assert()
        .success();
}

#[test]
fn verify_update_help() {
    assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .args(["update", "--help"])
        .assert()
        .success();
}

#[test]
fn verify_uninstall_help() {
    assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .args(["uninstall", "--help"])
        .assert()
        .success();
}

/// Runs `espup install` in an empty home, for a version without `x86_64-apple-darwin` builds.
fn install_on_unsupported_host(home: &std::path::Path, target: &str) -> String {
    let output = assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .args(["install", "-d", "x86_64-apple-darwin", "-t", target])
        .args(["-v", "1.91.0.0", "--skip-version-parse"])
        .env("HOME", home)
        .env("RUSTUP_HOME", home.join("rustup"))
        .env("CARGO_HOME", home.join("cargo"))
        // Without rustup, installations that are not rejected earlier fail before any change.
        .env("PATH", home)
        .assert()
        .failure()
        .get_output()
        .clone();
    assert!(!home.join("rustup").exists());
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn unsupported_host_is_rejected_before_installing() {
    let home = tempfile::tempdir().unwrap();
    let stderr = install_on_unsupported_host(home.path(), "esp32");
    assert!(stderr.contains("unsupported_host_version"), "{stderr}");
}

#[test]
fn riscv_targets_do_not_need_xtensa_rust_for_the_host() {
    let home = tempfile::tempdir().unwrap();
    let stderr = install_on_unsupported_host(home.path(), "esp32c3");
    assert!(stderr.contains("missing_rust"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn install_shows_rustup_errors() {
    use std::{fs, os::unix::fs::PermissionsExt};

    let dir = tempfile::tempdir().unwrap();
    let rustup = dir.path().join("rustup");
    fs::write(
        &rustup,
        "#!/bin/sh\n[ \"$1\" = --version ] && exit\necho 'error: rustup reason' >&2\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&rustup, fs::Permissions::from_mode(0o755)).unwrap();

    let output = assert_cmd::Command::new(assert_cmd::cargo_bin!("espup"))
        .args(["install", "--targets", "esp32c3", "--skip-version-parse"])
        .args(["--toolchain-version", "1.90.0.0"])
        .env("PATH", dir.path())
        .env("HOME", dir.path())
        .env("RUSTUP_HOME", dir.path().join("rustup-home"))
        .env("CARGO_HOME", dir.path().join("cargo-home"))
        .assert()
        .failure()
        .get_output()
        .clone();
    // The final error includes the reason, not only the log.
    let stderr = String::from_utf8(output.stderr).unwrap();
    let (_, error) = stderr.split_once("\nError: ").unwrap();
    assert!(
        error.contains("Failed to Install RISC-V targets"),
        "{stderr}"
    );
    assert!(error.contains("error: rustup reason"), "{stderr}");
}

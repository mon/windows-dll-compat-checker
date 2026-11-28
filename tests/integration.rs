use std::path::{Path, PathBuf};

use assert_cmd::Command;

fn cmd() -> Command {
    Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap()
}

fn test_libs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test_libs")
}

fn winxp_ini() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("premade_ini/winxp_x86_64_32bit_dlls.ini")
}

fn extend_ini(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test_libs/extend").join(name)
}

#[test]
fn valid_imports_pass() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", libs.join("test_system.dll").to_str().unwrap()])
        .args(["--system", libs.join("test_transitive.dll").to_str().unwrap()])
        .args(["--system", winxp_ini().to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn missing_transitive_dll_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", libs.join("test_system.dll").to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn transitive_import_from_input_dll_passes() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .arg(libs.join("test_transitive.dll"))
        .args(["--system", libs.join("test_system.dll").to_str().unwrap()])
        .args(["--system", winxp_ini().to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn partial_system_dll_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", libs.join("partial").join("test_system.dll").to_str().unwrap()])
        .args(["--system", libs.join("test_transitive.dll").to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn two_layer_extend_resolves_all_imports() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", extend_ini("top.ini").to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn two_layer_extend_missing_dll_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", extend_ini("base.ini").to_str().unwrap()])
        .assert()
        .failure();
}

fn forward_ini(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test_libs/forward").join(name)
}

#[test]
fn forward_chain_resolves() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", forward_ini("good.ini").to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn forward_to_missing_dll_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", forward_ini("missing_dll.ini").to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn forward_to_missing_export_fails_with_chain_in_error() {
    let libs = test_libs();
    let output = cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", forward_ini("missing_export.ini").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("forwards via 'impl_a.dll!DoesNotExist'"),
        "stderr missing forward chain: {stderr}"
    );
}

#[test]
fn forward_cycle_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", forward_ini("cycle.ini").to_str().unwrap()])
        .assert()
        .failure();
}

#[test]
fn os_version_at_limit_passes() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.exe"))
        .args(["--system", libs.join("test_system.dll").to_str().unwrap()])
        .args(["--system", libs.join("test_transitive.dll").to_str().unwrap()])
        .args(["--system", winxp_ini().to_str().unwrap()])
        .args(["--os-version", "5,1"])
        .assert()
        .success();
}

#[test]
fn os_version_exceeded_fails() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.exe"))
        .args(["--system", libs.join("test_system.dll").to_str().unwrap()])
        .args(["--system", libs.join("test_transitive.dll").to_str().unwrap()])
        .args(["--system", winxp_ini().to_str().unwrap()])
        .args(["--os-version", "5,0"])
        .assert()
        .failure();
}

fn apiset_ini(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("test_libs/apiset").join(name)
}

#[test]
fn api_set_resolves_via_schema_not_stub() {
    let libs = test_libs();
    cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", apiset_ini("good.ini").to_str().unwrap()])
        .assert()
        .success();
}

#[test]
fn api_set_host_missing_export_fails() {
    let libs = test_libs();
    let output = cmd()
        .arg(libs.join("test_input.dll"))
        .args(["--system", apiset_ini("host_missing_export.ini").to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("'transitive_impl.dll!TransFoo (api set)'"),
        "stderr missing api set redirect: {stderr}"
    );
    assert!(!stderr.contains("'Foo'"), "Foo should resolve via impl.dll: {stderr}");
}

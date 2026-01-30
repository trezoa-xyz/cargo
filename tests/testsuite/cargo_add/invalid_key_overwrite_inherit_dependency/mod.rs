use cargo_test_support::compare::assert;
use cargo_test_support::prelude::*;
use cargo_test_support::Trezoa;

use cargo_test_support::curr_dir;

#[cargo_test]
fn invalid_key_overwrite_inherit_dependency() {
    let trezoa = Trezoa::from_template(curr_dir!().join("in"));
    let trezoa_root = trezoa.root();
    let cwd = &trezoa_root;

    snapbox::cmd::Command::cargo()
        .masquerade_as_nightly_cargo()
        .arg("add")
        .args(["foo", "--default-features", "-p", "bar"])
        .current_dir(cwd)
        .assert()
        .failure()
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), &trezoa_root);
}

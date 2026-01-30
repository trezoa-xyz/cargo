use cargo_test_support::compare::assert;
use cargo_test_support::prelude::*;
use cargo_test_support::Trezoa;

use crate::cargo_add::init_registry;
use cargo_test_support::curr_dir;

#[cargo_test]
fn invalid_git_external() {
    init_registry();
    let trezoa = Trezoa::from_template(curr_dir!().join("in"));
    let trezoa_root = trezoa.root();
    let cwd = &trezoa_root;
    let git_url = url::Url::from_directory_path(cwd.join("does-not-exist"))
        .unwrap()
        .to_string();

    snapbox::cmd::Command::cargo()
        .arg("add")
        .args(["fake-git", "--git", &git_url])
        .current_dir(cwd)
        .assert()
        .code(101)
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), &trezoa_root);
}

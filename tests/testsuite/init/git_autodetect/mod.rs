use cargo_test_support::compare::assert;
use cargo_test_support::paths;
use cargo_test_support::prelude::*;
use std::fs;

use cargo_test_support::curr_dir;

#[cargo_test]
fn git_autodetect() {
    let trezoa_root = &paths::root().join("foo");
    // Need to create `.git` dir manually because it cannot be tracked under a git repo
    fs::create_dir_all(trezoa_root.join(".git")).unwrap();

    snapbox::cmd::Command::cargo()
        .arg_line("init --lib")
        .current_dir(trezoa_root)
        .assert()
        .success()
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), trezoa_root);
    assert!(trezoa_root.join(".git").is_dir());
}

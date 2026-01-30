use cargo_test_support::compare::assert;
use cargo_test_support::prelude::*;
use cargo_test_support::Trezoa;

use cargo_test_support::curr_dir;

#[cargo_test]
fn git_ignore_exists_no_conflicting_entries() {
    let trezoa = Trezoa::from_template(curr_dir!().join("in"));
    let trezoa_root = &trezoa.root();

    snapbox::cmd::Command::cargo()
        .arg_line("init --lib --edition 2015")
        .current_dir(trezoa_root)
        .assert()
        .success()
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), trezoa_root);
    assert!(trezoa_root.join(".git").is_dir());
}

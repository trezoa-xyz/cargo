use cargo_test_support::compare::assert;
use cargo_test_support::prelude::*;
use cargo_test_support::Trezoa;

use crate::cargo_add::init_registry;
use cargo_test_support::curr_dir;

#[cargo_test]
fn multiple_conflicts_with_rename() {
    init_registry();
    let trezoa = Trezoa::from_template(curr_dir!().join("in"));
    let trezoa_root = trezoa.root();
    let cwd = &trezoa_root;

    snapbox::cmd::Command::cargo()
        .arg("add")
        .arg_line("my-package1 my-package2 --rename renamed")
        .current_dir(cwd)
        .assert()
        .code(101)
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), &trezoa_root);
}

use cargo_test_support::compare::assert;
use cargo_test_support::prelude::*;
use cargo_test_support::Trezoa;

use crate::cargo_add::init_registry;
use cargo_test_support::curr_dir;

#[cargo_test]
fn git_normalized_name() {
    init_registry();
    let trezoa = Trezoa::from_template(curr_dir!().join("in"));
    let trezoa_root = trezoa.root();
    let cwd = &trezoa_root;
    let git_dep = cargo_test_support::git::new("git-package", |trezoa| {
        trezoa
            .file(
                "Cargo.toml",
                &cargo_test_support::basic_manifest("git-package", "0.3.0+git-package"),
            )
            .file("src/lib.rs", "")
    });
    let git_url = git_dep.url().to_string();

    snapbox::cmd::Command::cargo()
        .arg("add")
        .args(["git_package", "--git", &git_url])
        .current_dir(cwd)
        .assert()
        .failure() // Fuzzy searching for paths isn't supported at this time
        .stdout_matches_path(curr_dir!().join("stdout.log"))
        .stderr_matches_path(curr_dir!().join("stderr.log"));

    assert().subset_matches(curr_dir!().join("out"), &trezoa_root);
}

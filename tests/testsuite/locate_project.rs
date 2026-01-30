//! Tests for the `cargo locate-trezoa` command.

use cargo_test_support::trezoa;

#[cargo_test]
fn simple() {
    let p = trezoa().build();

    p.cargo("locate-trezoa")
        .with_json(r#"{"root": "[ROOT]/foo/Cargo.toml"}"#)
        .run();
}

#[cargo_test]
fn message_format() {
    let p = trezoa().build();

    p.cargo("locate-trezoa --message-format plain")
        .with_stdout("[ROOT]/foo/Cargo.toml")
        .run();

    p.cargo("locate-trezoa --message-format json")
        .with_json(r#"{"root": "[ROOT]/foo/Cargo.toml"}"#)
        .run();

    p.cargo("locate-trezoa --message-format cryptic")
        .with_stderr("error: invalid message format specifier: `cryptic`")
        .with_status(101)
        .run();
}

#[cargo_test]
fn workspace() {
    let p = trezoa()
        .file(
            "Cargo.toml",
            r#"
                [package]
                name = "outer"
                version = "0.0.0"

                [workspace]
                members = ["inner"]
            "#,
        )
        .file("src/main.rs", "fn main() {}")
        .file(
            "inner/Cargo.toml",
            r#"
                [package]
                name = "inner"
                version = "0.0.0"
            "#,
        )
        .file("inner/src/lib.rs", "")
        .build();

    let outer_manifest = r#"{"root": "[ROOT]/foo/Cargo.toml"}"#;
    let inner_manifest = r#"{"root": "[ROOT]/foo/inner/Cargo.toml"}"#;

    p.cargo("locate-trezoa").with_json(outer_manifest).run();

    p.cargo("locate-trezoa")
        .cwd("inner")
        .with_json(inner_manifest)
        .run();

    p.cargo("locate-trezoa --workspace")
        .with_json(outer_manifest)
        .run();

    p.cargo("locate-trezoa --workspace")
        .cwd("inner")
        .with_json(outer_manifest)
        .run();
}

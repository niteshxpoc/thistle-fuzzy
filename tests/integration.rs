use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("thistle_fuzzy")
        .unwrap()
        .assert()
        .success();
}
use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("eager_igloo_hub")
        .unwrap()
        .assert()
        .success();
}
//! `tests/scripts/*.nako3` を `rnako3` で実行し、同名の `*.out` と出力が一致するか確認する
use std::{fs, path::Path, process::Command};

#[test]
fn scripts_match_expected_output() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scripts");
    let mut count = 0;
    let mut failures = vec![];
    for entry in fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("nako3") {
            continue;
        }
        let output = Command::new(env!("CARGO_BIN_EXE_rnako3"))
            .current_dir(&dir) // エラー表示にファイル名だけが出るようにする
            .arg(path.file_name().unwrap())
            .output()
            .unwrap();
        let expected = fs::read_to_string(path.with_extension("out")).unwrap();
        let actual = String::from_utf8_lossy(&output.stdout);
        if !output.status.success() || actual.trim_end() != expected.trim_end() {
            failures.push(format!(
                "{}\n--- 期待値 ---\n{}\n--- 実際 ---\n{}{}",
                path.display(), expected, actual, String::from_utf8_lossy(&output.stderr)
            ));
        }
        count += 1;
    }
    assert!(count > 0, "テスト用のスクリプトがありません");
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn eval_option_can_use_cli_functions() {
    let output = Command::new(env!("CARGO_BIN_EXE_rnako3"))
        .args(["-e", "0秒待。「ok」を表示"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), "ok\n");
}

#[test]
fn eval_option_shows_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_rnako3"))
        .args(["-e", "1 2 3を表示"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("!!"));
}

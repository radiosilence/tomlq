use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

const DOC: &str = r#"
title = "say \"hi\"\nthere"
when = 1979-05-27
odd = nan
empty = {}

[package]
name = "tq"
version = "1.2.3"

[[bin]]
name = "a"

[[bin]]
name = "b"
"#;

fn tq(args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tq"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn stdout(args: &[&str], stdin: &str) -> String {
    let out = tq(args, stdin);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn string_is_quoted_toml_by_default() {
    assert_eq!(stdout(&["package.version"], DOC), "\"1.2.3\"\n");
}

#[test]
fn raw_prints_the_string_itself() {
    assert_eq!(stdout(&["-r", "title"], DOC), "say \"hi\"\nthere\n");
}

#[test]
fn table_prints_as_a_document() {
    assert_eq!(
        stdout(&["package"], DOC),
        "name = \"tq\"\nversion = \"1.2.3\"\n"
    );
}

#[test]
fn empty_table_prints_braces() {
    assert_eq!(stdout(&["empty"], DOC), "{}\n");
}

#[test]
fn numeric_segment_indexes_array() {
    assert_eq!(stdout(&["-r", "bin.1.name"], DOC), "b\n");
}

#[test]
fn json_output_writes_datetimes_and_nan_as_strings() {
    assert_eq!(stdout(&["-o", "json", "when"], DOC), "\"1979-05-27\"\n");
    assert_eq!(stdout(&["-o", "json", "odd"], DOC), "\"nan\"\n");
    assert_eq!(
        stdout(&["-o", "json", "package"], DOC),
        "{\"name\":\"tq\",\"version\":\"1.2.3\"}\n"
    );
}

#[test]
fn json_input_is_parsed_as_json() {
    assert_eq!(
        stdout(&["-i", "json", "-r", "a.b"], r#"{"a":{"b":"c\"d"}}"#),
        "c\"d\n"
    );
    assert!(!tq(&["-i", "json", "a"], "a = 1").status.success());
}

#[test]
fn missing_key_fails() {
    let out = tq(&["package.nope"], DOC);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("could not find pattern package.nope"));
}

#[test]
fn unreadable_file_names_the_path() {
    let out = tq(&["-f", "/nonexistent/tq.toml", "x"], "");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("/nonexistent/tq.toml"));
}

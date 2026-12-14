use super::*;
use googletest::prelude::*;

#[googletest::test]
fn test_detect_legacy_format() {
    let data = "account - username: user1, password: pass1".to_string();
    let parser = CredentialFileParser::new(data);

    expect_that!(parser.is_legacy_format(), eq(true));
}

#[googletest::test]
fn test_detect_jsonl_format() {
    let data = r#"{"account":"github","username":"foo","password":"bar","ts":"2026-03-31T10:00:00Z","history":[]}"#.to_string();
    let parser = CredentialFileParser::new(data);

    expect_that!(parser.is_legacy_format(), eq(false));
}

#[googletest::test]
fn test_parse_legacy_format() {
    let data = "account - username: user1, password: pass1\n\
                account - username: user2, password: p@ss, with, commas\n\
                account3 - username: user3, password: pass3"
        .to_string();

    let parser = CredentialFileParser::new(data);
    let result = parser.get_all_credentials();

    expect_that!(result.len(), eq(3));
    let val = result
        .get(&("account".to_string(), "user2".to_string()))
        .unwrap();
    expect_that!(val.account, eq("account"));
    expect_that!(val.username, eq("user2"));
    expect_that!(val.password, eq("p@ss, with, commas"));
}

#[googletest::test]
fn test_parse_jsonl_format() {
    let line1 = r#"{"account":"github","username":"foo","password":"bar","ts":"2026-03-31T10:00:00Z","history":[]}"#;
    let line2 = r#"{"account":"bank","username":"baz","password":"secret","ts":"2026-03-30T10:00:00Z","history":[{"password":"old","ts":"2026-03-01T10:00:00Z"}]}"#;
    let data = format!("{}\n{}", line1, line2);

    let parser = CredentialFileParser::new(data);
    let result = parser.parse_all().unwrap();

    expect_that!(result.len(), eq(2));

    let github = result
        .get(&("github".to_string(), "foo".to_string()))
        .unwrap();
    expect_that!(github.password, eq("bar"));
    expect_that!(github.ts, eq("2026-03-31T10:00:00Z"));
    expect_that!(github.history.len(), eq(0));

    let bank = result
        .get(&("bank".to_string(), "baz".to_string()))
        .unwrap();
    expect_that!(bank.password, eq("secret"));
    expect_that!(bank.history.len(), eq(1));
    expect_that!(bank.history[0].password, eq("old"));
}

#[googletest::test]
fn test_parse_all_rejects_corrupt_jsonl_line() {
    let valid = r#"{"account":"github","username":"foo","password":"bar","ts":"2026-03-31T10:00:00Z","history":[]}"#;
    let broken = r#"{"account":"broken","missing_fields":true}"#;
    let parser = CredentialFileParser::new(format!("{}\n{}", valid, broken));

    let result = parser.parse_all();
    expect_that!(result, err(matches_pattern!(FileError::CorruptFile(_))));
}

#[googletest::test]
fn test_parse_legacy_format_failure_wrong_format() {
    let data = "account: username: user1 password: pass1\n".to_string();
    let parser = CredentialFileParser::new(data);
    let result = parser.get_all_credentials();

    expect_pred!(result.is_empty())
}

#[googletest::test]
fn test_serialize_credentials_to_jsonl_is_deterministic() {
    let mut creds: CredentialHashMap = HashMap::new();
    creds.insert(
        ("z-site".to_string(), "bob".to_string()),
        Credential::new("z-site".to_string(), "bob".to_string(), "p1".to_string()),
    );
    creds.insert(
        ("alpha".to_string(), "alice".to_string()),
        Credential::new("alpha".to_string(), "alice".to_string(), "p2".to_string()),
    );

    let jsonl = CredentialFileParser::serialize_to_jsonl(&creds);
    let lines: Vec<&str> = jsonl.lines().collect();

    expect_that!(lines.len(), eq(2));

    let first: Credential = serde_json::from_str(lines[0]).unwrap();
    let second: Credential = serde_json::from_str(lines[1]).unwrap();
    expect_that!(first.account, eq("alpha"));
    expect_that!(second.account, eq("z-site"));
}

#[googletest::test]
fn test_empty_data() {
    let parser = CredentialFileParser::new(String::new());
    let result = parser.get_all_credentials();

    expect_pred!(result.is_empty());
}

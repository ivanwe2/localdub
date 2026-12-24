//! Notifications: the ntfy topic and the page's address, as settings.json keeps them.
//! The engine sends the messages (src/localdub/notify.py); here the two addresses are checked
//! before they are saved, so what was checked is exactly what the engine reads.

use std::path::Path;

use reqwest::Url;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// The two addresses in settings.json's "notify": where the push messages go, and where they open.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Notify {
    #[serde(default)]
    pub ntfy: String,
    #[serde(default)]
    pub page_url: String,
}

const NTFY_EXAMPLE: &str = "https://ntfy.sh/my-topic";
const PAGE_EXAMPLE: &str = "http://localhost:8080";
const MAX_URL: usize = 2048;
const TOPIC_FIELD: &str = "The topic's address";
const PAGE_FIELD: &str = "This page's address";

/// One reason for a refused address: what is wrong, then what a right one looks like.
fn reason(field: &str, what: &str, example: &str) -> String {
    format!("{field} {what} It should look like {example}.")
}

/// The ntfy topic as it is saved: trimmed, "" for off, or why it can't be used.
pub fn check_ntfy(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    let url = parse(text, TOPIC_FIELD, NTFY_EXAMPLE)?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err(reason(
            TOPIC_FIELD,
            "can't hold a user name or password: a protected topic's token goes in the environment variable NTFY_TOKEN.",
            NTFY_EXAMPLE,
        ));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(reason(
            TOPIC_FIELD,
            "can't have a ? or # in it.",
            NTFY_EXAMPLE,
        ));
    }
    // the engine takes the last part of the path as the topic and the rest as the server
    let path = url.path().trim_end_matches('/');
    if path.is_empty() {
        return Err(reason(
            "The topic's name",
            "is missing at the end of the topic's address.",
            NTFY_EXAMPLE,
        ));
    }
    let parts: Vec<&str> = path.split('/').skip(1).collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(reason(
            TOPIC_FIELD,
            "has two slashes in a row (//).",
            NTFY_EXAMPLE,
        ));
    }
    let Some(topic) = parts.last().copied() else {
        return Err(reason(
            "The topic's name",
            "is missing at the end of the topic's address.",
            NTFY_EXAMPLE,
        ));
    };
    if !is_topic(topic) {
        return Err(reason(
            "The topic's name",
            "can only have the letters a to z and A to Z, digits, - and _, at most 64 of them.",
            NTFY_EXAMPLE,
        ));
    }
    Ok(saved(&url))
}

/// The page's address as it is saved: trimmed, "" for none, or why it can't be used.
pub fn check_page_url(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(String::new());
    }
    let url = parse(text, PAGE_FIELD, PAGE_EXAMPLE)?;
    if !url.username().is_empty() || url.password().is_some() {
        return Err(reason(
            PAGE_FIELD,
            "can't hold a user name or password.",
            PAGE_EXAMPLE,
        ));
    }
    if url.query().is_some() || url.fragment().is_some() {
        return Err(reason(
            PAGE_FIELD,
            "goes only up to the # or ?: leave out the rest.",
            PAGE_EXAMPLE,
        ));
    }
    Ok(saved(&url))
}

/// The address trimmed and parsed, or why it isn't one: at most 2048 characters, starting with
/// http:// or https://.
fn parse(text: &str, field: &str, example: &str) -> Result<Url, String> {
    if text.chars().count() > MAX_URL {
        return Err(reason(
            field,
            &format!("is too long: {MAX_URL} characters at most."),
            example,
        ));
    }
    let starts = |prefix: &str| {
        text.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    };
    if !starts("http://") && !starts("https://") {
        let what = if field == TOPIC_FIELD {
            "has to start with https:// (or http://)."
        } else {
            "has to start with http:// or https://."
        };
        return Err(reason(field, what, example));
    }
    Url::parse(text).map_err(|_| reason(field, "isn't a web address.", example))
}

/// The address as the engine will read it: the parsed spelling, without slashes at its end.
fn saved(url: &Url) -> String {
    url.as_str().trim_end_matches('/').to_string()
}

/// ntfy's own rule for a topic's name: letters, digits, '-' and '_', 1 to 64 of them.
fn is_topic(s: &str) -> bool {
    (1..=64).contains(&s.chars().count())
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// The notifications settings in `<home>/settings.json`; both "" when there are none.
pub fn read(home: &Path) -> Result<Notify, String> {
    let path = home.join("settings.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Notify::default()),
        Err(e) => return Err(format!("settings.json: {e}")),
    };
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("settings.json: {e}"))?;
    let Some(root) = value.as_object() else {
        return Err("settings.json isn't a JSON object".into());
    };
    let Some(notify) = root.get("notify").and_then(Value::as_object) else {
        return Ok(Notify::default());
    };
    let field = |name: &str| {
        notify
            .get(name)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string()
    };
    Ok(Notify {
        ntfy: field("ntfy"),
        page_url: field("page_url"),
    })
}

/// Saves the two addresses in `<home>/settings.json`, keeping every other key and its order.
/// A file that can't be read or isn't a JSON object is refused and left as it is.
pub fn save(home: &Path, notify: &Notify) -> Result<(), String> {
    let path = home.join("settings.json");
    let mut root = match std::fs::read_to_string(&path) {
        Ok(text) => {
            let value: Value =
                serde_json::from_str(&text).map_err(|e| format!("settings.json: {e}"))?;
            match value {
                Value::Object(root) => root,
                _ => return Err("settings.json isn't a JSON object".into()),
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Map::new(),
        Err(e) => return Err(format!("settings.json: {e}")),
    };
    let entry = root
        .entry("notify".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !entry.is_object() {
        *entry = Value::Object(Map::new());
    }
    let section = entry.as_object_mut().expect("made an object above");
    section.insert("ntfy".into(), Value::String(notify.ntfy.clone()));
    section.insert("page_url".into(), Value::String(notify.page_url.clone()));

    let mut text = serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| format!("settings.json: {e}"))?;
    text.push('\n');
    std::fs::create_dir_all(home).map_err(|e| format!("settings.json: {e}"))?;
    let tmp = home.join("settings.json.tmp");
    std::fs::write(&tmp, text).map_err(|e| format!("settings.json: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("settings.json: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_topic_that_is_not_an_address_is_refused_with_a_reason() {
        for (text, reason) in [
            (
                "my-topic",
                "The topic's address has to start with https:// (or http://). It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "ntfy.sh/my-topic",
                "The topic's address has to start with https:// (or http://). It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "ftp://ntfy.sh/my-topic",
                "The topic's address has to start with https:// (or http://). It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh:99999/my-topic",
                "The topic's address isn't a web address. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh/my-topic?x=1",
                "The topic's address can't have a ? or # in it. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh/my-topic#frag",
                "The topic's address can't have a ? or # in it. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://user:secret@ntfy.sh/my-topic",
                "The topic's address can't hold a user name or password: a protected topic's token goes in the environment variable NTFY_TOKEN. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh",
                "The topic's name is missing at the end of the topic's address. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh/",
                "The topic's name is missing at the end of the topic's address. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh//my-topic",
                "The topic's address has two slashes in a row (//). It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh/my.topic",
                "The topic's name can only have the letters a to z and A to Z, digits, - and _, at most 64 of them. It should look like https://ntfy.sh/my-topic.",
            ),
            (
                "https://ntfy.sh/ü",
                "The topic's name can only have the letters a to z and A to Z, digits, - and _, at most 64 of them. It should look like https://ntfy.sh/my-topic.",
            ),
        ] {
            let err = check_ntfy(text).expect_err(text);
            assert_eq!(err, reason, "{text}");
        }
        let long = format!("https://ntfy.sh/{}", "a".repeat(2048));
        let err = check_ntfy(&long).expect_err("too long");
        assert_eq!(
            err,
            "The topic's address is too long: 2048 characters at most. It should look like https://ntfy.sh/my-topic."
        );
        let long_topic = format!("https://ntfy.sh/{}", "a".repeat(65));
        let err = check_ntfy(&long_topic).expect_err("topic too long");
        assert_eq!(
            err,
            "The topic's name can only have the letters a to z and A to Z, digits, - and _, at most 64 of them. It should look like https://ntfy.sh/my-topic."
        );
    }

    #[test]
    fn a_topic_is_saved_as_the_address_it_was_checked_as() {
        assert_eq!(check_ntfy("").unwrap(), "");
        assert_eq!(check_ntfy("   ").unwrap(), "");
        assert_eq!(
            check_ntfy("https://ntfy.sh/my-topic/").unwrap(),
            "https://ntfy.sh/my-topic"
        );
        assert_eq!(
            check_ntfy("  https://ntfy.sh/my-topic  ").unwrap(),
            "https://ntfy.sh/my-topic"
        );
        assert_eq!(
            check_ntfy("http://192.168.1.5:8090/dub").unwrap(),
            "http://192.168.1.5:8090/dub"
        );
        assert_eq!(
            check_ntfy("https://example.org/ntfy/my-topic").unwrap(),
            "https://example.org/ntfy/my-topic"
        );
    }

    #[test]
    fn a_page_address_that_is_not_an_address_is_refused_with_a_reason() {
        for (text, reason) in [
            (
                "localhost:8080",
                "This page's address has to start with http:// or https://. It should look like http://localhost:8080.",
            ),
            (
                "ftp://localhost:8080",
                "This page's address has to start with http:// or https://. It should look like http://localhost:8080.",
            ),
            (
                "http://localhost:99999",
                "This page's address isn't a web address. It should look like http://localhost:8080.",
            ),
            (
                "http://user:secret@localhost:8080",
                "This page's address can't hold a user name or password. It should look like http://localhost:8080.",
            ),
            (
                "http://localhost:8080/#/models",
                "This page's address goes only up to the # or ?: leave out the rest. It should look like http://localhost:8080.",
            ),
            (
                "http://localhost:8080/?x=1",
                "This page's address goes only up to the # or ?: leave out the rest. It should look like http://localhost:8080.",
            ),
        ] {
            let err = check_page_url(text).expect_err(text);
            assert_eq!(err, reason, "{text}");
        }
        let long = format!("http://localhost:8080/{}", "a".repeat(2048));
        let err = check_page_url(&long).expect_err("too long");
        assert_eq!(
            err,
            "This page's address is too long: 2048 characters at most. It should look like http://localhost:8080."
        );
    }

    #[test]
    fn a_page_address_is_saved_as_the_address_it_was_checked_as() {
        assert_eq!(check_page_url("").unwrap(), "");
        assert_eq!(check_page_url("  ").unwrap(), "");
        assert_eq!(
            check_page_url("http://localhost:8080").unwrap(),
            "http://localhost:8080"
        );
        assert_eq!(
            check_page_url("http://localhost:8080/").unwrap(),
            "http://localhost:8080"
        );
        assert_eq!(
            check_page_url("https://dub.example.org/app").unwrap(),
            "https://dub.example.org/app"
        );
    }

    #[test]
    fn no_settings_file_means_no_notifications() {
        let home = tempfile::tempdir().unwrap();
        assert_eq!(read(home.path()).unwrap(), Notify::default());
    }

    #[test]
    fn a_missing_or_odd_notify_section_reads_as_empty() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("settings.json");

        std::fs::write(&path, r#"{"llm_url": "http://127.0.0.1:9876"}"#).unwrap();
        assert_eq!(read(home.path()).unwrap(), Notify::default());

        std::fs::write(&path, r#"{"notify": "off"}"#).unwrap();
        assert_eq!(read(home.path()).unwrap(), Notify::default());

        std::fs::write(&path, r#"{"notify": {"ntfy": 5, "page_url": true}}"#).unwrap();
        assert_eq!(read(home.path()).unwrap(), Notify::default());

        std::fs::write(&path, r#"{"notify": {"ntfy": "https://ntfy.sh/a"}}"#).unwrap();
        assert_eq!(
            read(home.path()).unwrap(),
            Notify {
                ntfy: "https://ntfy.sh/a".into(),
                page_url: String::new(),
            }
        );
    }

    #[test]
    fn saving_writes_only_the_notify_section_and_keeps_the_rest_in_order() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"translate_effort": "low", "notify": {"page_url": "http://localhost:8080", "min_seconds": 60, "ntfy": "https://ntfy.sh/old"}, "llm_url": "http://127.0.0.1:9876"}"#,
        )
        .unwrap();

        save(
            home.path(),
            &Notify {
                ntfy: "https://ntfy.sh/new".into(),
                page_url: "http://localhost:8080".into(),
            },
        )
        .unwrap();

        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            "{\n  \"translate_effort\": \"low\",\n  \"notify\": {\n    \"page_url\": \"http://localhost:8080\",\n    \"min_seconds\": 60,\n    \"ntfy\": \"https://ntfy.sh/new\"\n  },\n  \"llm_url\": \"http://127.0.0.1:9876\"\n}\n"
        );
        assert!(!home.path().join("settings.json.tmp").exists());
    }

    #[test]
    fn emptying_the_topic_keeps_the_page_address_and_min_seconds() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"notify": {"min_seconds": 120, "ntfy": "https://ntfy.sh/old", "page_url": "http://localhost:8080"}}"#,
        )
        .unwrap();

        save(
            home.path(),
            &Notify {
                ntfy: String::new(),
                page_url: "http://localhost:8080".into(),
            },
        )
        .unwrap();

        assert_eq!(
            read(home.path()).unwrap(),
            Notify {
                ntfy: String::new(),
                page_url: "http://localhost:8080".into(),
            }
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"min_seconds\": 120"), "{text}");
    }

    #[test]
    fn a_notify_that_is_not_an_object_is_replaced() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("settings.json");
        std::fs::write(
            &path,
            r#"{"notify": "off", "llm_url": "http://127.0.0.1:9876"}"#,
        )
        .unwrap();

        save(
            home.path(),
            &Notify {
                ntfy: "https://ntfy.sh/my-topic".into(),
                page_url: String::new(),
            },
        )
        .unwrap();

        assert_eq!(
            read(home.path()).unwrap(),
            Notify {
                ntfy: "https://ntfy.sh/my-topic".into(),
                page_url: String::new(),
            }
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"llm_url\""), "{text}");
    }

    #[test]
    fn a_new_file_holds_only_the_notify_section() {
        let home = tempfile::tempdir().unwrap();
        save(
            home.path(),
            &Notify {
                ntfy: "https://ntfy.sh/my-topic".into(),
                page_url: "http://localhost:8080".into(),
            },
        )
        .unwrap();

        let text = std::fs::read_to_string(home.path().join("settings.json")).unwrap();
        assert_eq!(
            text,
            "{\n  \"notify\": {\n    \"ntfy\": \"https://ntfy.sh/my-topic\",\n    \"page_url\": \"http://localhost:8080\"\n  }\n}\n"
        );
    }

    #[test]
    fn a_broken_file_is_refused_and_left_as_it_was() {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("settings.json");
        for broken in ["{\"notify\": ", "[1, 2]", "\"just a string\""] {
            std::fs::write(&path, broken).unwrap();
            assert!(read(home.path()).is_err(), "{broken}");
            let err = save(
                home.path(),
                &Notify {
                    ntfy: "https://ntfy.sh/my-topic".into(),
                    page_url: String::new(),
                },
            )
            .expect_err(broken);
            assert!(err.contains("settings.json"), "{err}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), broken);
            assert!(!home.path().join("settings.json.tmp").exists());
        }
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_is_refused() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("settings.json")).unwrap();
        assert!(read(home.path()).is_err());
        assert!(save(home.path(), &Notify::default()).is_err());
    }
}

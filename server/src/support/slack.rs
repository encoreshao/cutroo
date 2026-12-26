//! A finished job's message, posted to a Slack incoming webhook.

use serde_json::{json, Value};
use std::time::Duration;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Report {
    pub title: String,
    pub status: Option<Status>,
    pub summary: Option<String>,
    pub fields: Vec<Field>,
    pub footer: Vec<Link>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub state: State,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Field {
    pub label: String,
    pub value: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Link {
    pub text: String,
    pub url: Option<String>,
}

/// Slack's own escaping: with these three replaced, no text can mention or link.
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn linked(text: &str, url: Option<&str>) -> String {
    match url {
        Some(u) => format!("<{}|{}>", esc(u).replace('|', "%7C"), esc(text)),
        None => esc(text),
    }
}

/// `s` cut to Slack's limit for a block's text.
fn cut(s: String, max: usize) -> String {
    if s.chars().count() <= max {
        return s;
    }
    s.chars().take(max - 1).chain(['…']).collect()
}

impl Report {
    pub fn payload(&self) -> Value {
        let mut text = format!("*{}*", esc(&self.title));
        if let Some(s) = &self.status {
            let mark = match s.state {
                State::Done => ":white_check_mark:",
                State::Failed => ":x:",
            };
            text = format!("{mark} {text} · {}", esc(&s.text));
        }
        if let Some(s) = &self.summary {
            text.push_str(&format!("\n{}", esc(s)));
        }
        let section = |t: String| json!({"type": "section", "text": {"type": "mrkdwn", "text": cut(t, 3000)}});
        let mut blocks = vec![section(text)];
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|f| {
                format!(
                    "*{}:* {}",
                    esc(&f.label),
                    linked(&f.value, f.url.as_deref())
                )
            })
            .collect();
        if !fields.is_empty() {
            blocks.push(section(fields.join("\n")));
        }
        let footer: Vec<String> = self
            .footer
            .iter()
            .map(|l| linked(&l.text, l.url.as_deref()))
            .collect();
        if !footer.is_empty() {
            blocks.push(json!({"type": "context", "elements": [{"type": "mrkdwn", "text": footer.join(" · ")}]}));
        }
        json!({"text": esc(&self.title), "blocks": blocks})
    }
}

/// Only Slack's own webhook addresses are accepted, so a job's details go nowhere else.
pub fn valid_webhook(url: &str) -> bool {
    url.strip_prefix("https://hooks.slack.com/")
        .is_some_and(|rest| {
            (rest.starts_with("services/")
                || rest.starts_with("triggers/")
                || rest.starts_with("workflows/"))
                && rest
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_'))
        })
}

/// Post `report`; the error never contains the address, which is a secret.
pub fn send(webhook: &str, report: &Report) -> Result<(), String> {
    if !valid_webhook(webhook) {
        return Err("not a Slack webhook address".to_string());
    }
    match ureq::post(webhook)
        .timeout(Duration::from_secs(10))
        .send_json(report.payload())
    {
        Ok(_) => Ok(()),
        Err(ureq::Error::Status(code, _)) => Err(format!("Slack answered {code}")),
        Err(ureq::Error::Transport(t)) => Err(format!("could not reach Slack ({:?})", t.kind())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_cannot_mention_anyone_or_break_out_of_a_link() {
        let r = Report {
            title: "<!channel> ready".into(),
            fields: vec![Field {
                label: "Made from".into(),
                value: "a>b".into(),
                url: Some("https://x.y/a|b".into()),
            }],
            ..Report::default()
        };
        let text = r.payload().to_string();
        assert!(!text.contains("<!channel>"), "{text}");
        assert!(text.contains("<https://x.y/a%7Cb|a&gt;b>"), "{text}");
    }

    #[test]
    fn only_slacks_own_webhook_addresses_are_accepted() {
        assert!(valid_webhook("https://hooks.slack.com/services/T0/B0/abc"));
        for bad in [
            "http://hooks.slack.com/services/T0/B0/abc",
            "https://hooks.slack.com.evil.example/services/x",
            "https://hooks.slack.com/services/x?y=1",
            "https://example.com/",
            "",
        ] {
            assert!(!valid_webhook(bad), "{bad}");
        }
    }
}

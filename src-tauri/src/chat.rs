use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

pub struct ParsedChat {
    pub per_sec: Vec<f32>,
    pub hype_per_sec: Vec<f32>,
    pub messages: Vec<(f64, String)>,
}

pub fn hype_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(wk(wk)+|wkwk\w*|panik|anjay|anjir|kocak|bocil(?:\s+(?:kematian|dengki))?|detsokripi|detsit|alomani|skem|gg+|ngakak|lol|lmao|oh\s+no+|just\s+wow)\b|(?:wow[\s,!]+){2,}|\?{3,}"
        )
        .unwrap()
    })
}

pub fn parse_live_chat_jsonl(content: &str, duration: f64) -> ParsedChat {
    let total_secs = duration.ceil().max(1.0) as usize;
    let mut per_sec = vec![0.0f32; total_secs];
    let mut hype_per_sec = vec![0.0f32; total_secs];
    let mut messages = Vec::new();
    let re = hype_regex();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let Some(replay) = v.get("replayChatItemAction") else {
            continue;
        };
        let offset_ms = replay
            .get("videoOffsetTimeMsec")
            .and_then(|m| {
                m.as_str()
                    .and_then(|s| s.parse::<i64>().ok())
                    .or_else(|| m.as_i64())
            })
            .unwrap_or(-1);
        if offset_ms < 0 {
            continue;
        }
        let sec_f = offset_ms as f64 / 1000.0;
        let sec = (sec_f as usize).min(total_secs - 1);

        let mut text_buf = String::new();
        if let Some(actions) = replay.get("actions").and_then(|a| a.as_array()) {
            for act in actions {
                if let Some(runs) = act
                    .pointer("/addChatItemAction/item/liveChatTextMessageRenderer/message/runs")
                    .and_then(|r| r.as_array())
                {
                    for run in runs {
                        if let Some(t) = run.get("text").and_then(|t| t.as_str()) {
                            text_buf.push_str(t);
                        }
                    }
                }
            }
        }
        let msg = text_buf.trim().to_string();
        if msg.is_empty() {
            continue;
        }
        per_sec[sec] += 1.0;
        if re.is_match(&msg) {
            hype_per_sec[sec] += 1.0;
        }
        messages.push((sec_f, msg));
    }

    ParsedChat {
        per_sec,
        hype_per_sec,
        messages,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_live_chat_and_detects_hype() {
        let jsonl = r#"
{"replayChatItemAction":{"videoOffsetTimeMsec":"12500","actions":[{"addChatItemAction":{"item":{"liveChatTextMessageRenderer":{"message":{"runs":[{"text":"WKWKWK "},{"emoji":{"emojiId":"x"}},{"text":"PANIK!!"}]}}}}}]}}
{"replayChatItemAction":{"videoOffsetTimeMsec":"12800","actions":[{"addChatItemAction":{"item":{"liveChatTextMessageRenderer":{"message":{"runs":[{"text":"halo bang"}]}}}}}]}}
{"replayChatItemAction":{"videoOffsetTimeMsec":"-500","actions":[]}}
"#;
        let parsed = parse_live_chat_jsonl(jsonl, 30.0);
        assert_eq!(parsed.per_sec[12], 2.0);
        assert_eq!(parsed.hype_per_sec[12], 1.0);
        assert_eq!(parsed.messages.len(), 2);
        assert_eq!(parsed.messages[0].1, "WKWKWK PANIK!!");
    }
}

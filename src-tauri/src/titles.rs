use crate::models::CaptionWord;
use std::collections::HashMap;

const STOPWORDS: &[&str] = &[
    "yang", "dan", "ini", "itu", "aku", "gue", "gua", "lu", "loe", "kamu", "dia", "kita",
    "ada", "gak", "ga", "nggak", "enggak", "tidak", "udah", "sudah", "sih", "aja", "dong",
    "deh", "nih", "tuh", "kan", "kok", "lagi", "mau", "bisa", "jadi", "kalo", "kalau",
    "buat", "dari", "untuk", "sama", "bang", "banget", "the", "and", "you", "for", "that",
    "this", "with", "are", "was", "have", "not", "but", "what", "all",
];

fn normalize_token(tok: &str) -> String {
    let clean: String = tok
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_uppercase();
    if clean.starts_with("WK") && clean.chars().all(|c| c == 'W' || c == 'K') && clean.len() >= 4 {
        return "WKWK".to_string();
    }
    clean
}

pub fn generate_title_and_tags(
    rank: usize,
    streamer: &str,
    start: f64,
    end: f64,
    chat_msgs: &[(f64, String)],
    words: &[CaptionWord],
) -> (String, Vec<String>) {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (sec, msg) in chat_msgs {
        if *sec < start || *sec > end {
            continue;
        }
        for raw in msg.split_whitespace() {
            let tok = normalize_token(raw);
            if tok.len() < 3 {
                continue;
            }
            let lower = tok.to_lowercase();
            if STOPWORDS.contains(&lower.as_str()) {
                continue;
            }
            *counts.entry(tok).or_insert(0) += 1;
        }
    }

    let kw = counts
        .into_iter()
        .max_by_key(|(_, c)| *c)
        .map(|(k, _)| k)
        .or_else(|| {
            words
                .iter()
                .find(|w| w.start >= start && w.end <= end && w.kind == "hype")
                .map(|w| normalize_token(&w.text))
                .filter(|s| !s.is_empty())
        })
        .unwrap_or_else(|| "MOMEN INI".to_string());

    let streamer_clean = if streamer.trim().is_empty() {
        "STREAMER"
    } else {
        streamer.trim()
    };
    let streamer_tag: String = streamer_clean
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();
    let kw_tag: String = kw
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<String>()
        .to_lowercase();

    let title = match rank % 5 {
        0 => format!("DETIK-DETIK {kw}!! 😱 | {streamer_clean}"),
        1 => format!("{streamer_clean} PANIK PARAH GARA-GARA {kw} 🤣"),
        2 => format!("CHAT SAMPE NGAKAK: \"{kw}\" 💀"),
        3 => format!("NGGAK NYANGKA {kw}... 😳 | {streamer_clean}"),
        _ => format!("{kw}?! INI SIH KOCAK BANGET 🤣 #{streamer_tag}"),
    };

    let mut hashtags = vec![
        "#fyp".to_string(),
        if streamer_tag.is_empty() {
            "#streamer".to_string()
        } else {
            format!("#{streamer_tag}")
        },
        "#clipper".to_string(),
        "#gamingindonesia".to_string(),
    ];
    if !kw_tag.is_empty() {
        hashtags.push(format!("#{kw_tag}"));
    }

    (title, hashtags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_frequent_chat_keyword() {
        let msgs = vec![
            (10.0, "panik panik".into()),
            (11.0, "wkwkwkwk panik banget".into()),
            (12.0, "yang ini ada".into()),
        ];
        let (title, tags) = generate_title_and_tags(0, "Windah", 5.0, 20.0, &msgs, &[]);
        assert!(title.contains("PANIK"));
        assert!(tags.contains(&"#windah".to_string()));
        assert!(tags.contains(&"#panik".to_string()));
    }
}

//! `knowledge/notes.jsonl`(変換の要点)を読み、変換レポートの末尾に添える。

const NOTES: &str = include_str!("../knowledge/notes.jsonl");

pub fn section(pair: &str) -> String {
    let mut out = String::from("\n## 参考(知識庫) / Notes from the knowledge base\n\n");
    for line in NOTES.lines() {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(line) else {
            continue;
        };
        let s = |k: &str| v[k].as_str().unwrap_or("").to_string();
        if s("pair") == pair {
            out.push_str(&format!("- {} / {} <{}>\n", s("ja"), s("en"), s("ref")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_note_is_valid_and_both_pairs_have_notes() {
        for line in super::NOTES.lines() {
            serde_json::from_str::<serde_json::Value>(line).unwrap();
        }
        for pair in ["rust-python", "php-fastapi"] {
            assert!(super::section(pair).contains("\n- "), "{pair}");
        }
    }
}

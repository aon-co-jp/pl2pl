//! `knowledge/notes.jsonl`(変換の要点)を読み、変換レポートの末尾に添える。

const NOTES: &str = include_str!("../knowledge/notes.jsonl");
/// 手元の AI が作った未確認の要点(`tools/knowledge.py digest`)。
const AUTO: &str = include_str!("../knowledge/notes_auto.jsonl");

/// その組の未確認の要点(新しい順に最大 `max` 件)。AI への質問の材料と、レポートに使う。
pub fn digest(pair: &str, max: usize) -> Vec<String> {
    pick(AUTO, pair, max)
}

fn pick(text: &str, pair: &str, max: usize) -> Vec<String> {
    let mut rows: Vec<serde_json::Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["pair"].as_str() == Some(pair))
        .collect();
    rows.sort_by(|a, b| b["made"].as_str().cmp(&a["made"].as_str()));
    rows.iter()
        .take(max)
        .filter_map(|v| v["ja"].as_str().map(String::from))
        .collect()
}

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
    for note in digest(pair, 5) {
        out.push_str(&format!("- [未確認・AI要約 / unverified] {note}\n"));
    }
    out
}

/// 知識庫に要点がある変換なら、書き終えたレポートの末尾へ足す。
pub fn append(out: &std::path::Path, cmd: &str) -> std::io::Result<()> {
    let pair = match cmd {
        "php" => "php-fastapi",
        "rust2py" => "rust-python",
        _ => return Ok(()),
    };
    let path = out.join("PL2PL-REPORT.md");
    let report = std::fs::read_to_string(&path)?;
    std::fs::write(path, report + &section(pair))
}

#[cfg(test)]
mod tests {
    #[test]
    fn auto_digest_is_newest_first_and_per_pair() {
        let text = "{\"pair\":\"a\",\"ja\":\"old\",\"made\":\"1\"}\n{\"pair\":\"b\",\"ja\":\"x\",\"made\":\"3\"}\n{\"pair\":\"a\",\"ja\":\"new\",\"made\":\"2\"}\n";
        assert_eq!(super::pick(text, "a", 1), ["new"]);
    }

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

//! No dictionary. Adjacent Han/Kana/Hangul characters form bigrams.
//! Unigrams are indexed for one-character queries, but cannot match reversed pairs.
fn cjk(c: char) -> bool {
    matches!(c as u32,0x2e80..=0x2fff|0x3040..=0x30ff|0x3400..=0x4dbf|0x4e00..=0x9fff|
        0xac00..=0xd7af|0xf900..=0xfaff|0x20000..=0x323af)
}

pub(super) fn tokenize(value: &str, query: bool, mut emit: impl FnMut(&str)) {
    let mut chars = value.chars().flat_map(char::to_lowercase).peekable();
    let mut word = String::new();
    let mut prev = None;
    while let Some(c) = chars.next() {
        if cjk(c) {
            if !word.is_empty() {
                emit(&word);
                word.clear();
            }
            if let Some(p) = prev {
                word.push(p);
                word.push(c);
                emit(&word);
                word.clear();
            }
            if !query || (prev.is_none() && !chars.peek().is_some_and(|&x| cjk(x))) {
                emit(c.encode_utf8(&mut [0; 4]));
            }
            prev = Some(c);
        } else {
            prev = None;
            if c.is_alphanumeric() {
                if word.len() < 96 {
                    word.push(c);
                }
            } else if !word.is_empty() {
                emit(&word);
                word.clear();
            }
        }
    }
    if !word.is_empty() {
        emit(&word);
    }
}

#[test]
fn cjk_pairs_and_words() {
    let mut tokens = vec![];
    tokenize("Rust/全文检索 · 库 UI", true, |s| {
        tokens.push(s.to_owned())
    });
    assert_eq!(tokens, ["rust", "全文", "文检", "检索", "库", "ui"]);
}

const REQUEST_CHARS: usize = 200;

pub fn split(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut length = 0;
    for word in text.split_whitespace() {
        let word: Vec<char> = word.chars().collect();
        for piece in word.chunks(REQUEST_CHARS) {
            if length > 0 && length + 1 + piece.len() > REQUEST_CHARS {
                parts.push(std::mem::take(&mut part));
                length = 0;
            }
            if length > 0 {
                part.push(' ');
                length += 1;
            }
            part.extend(piece);
            length += piece.len();
        }
    }
    if length > 0 {
        parts.push(part);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_one_part() {
        assert_eq!(split("hello there"), ["hello there"]);
        assert!(split("").is_empty());
    }

    #[test]
    fn long_text_keeps_every_word_within_the_limit() {
        let text = "wörd ".repeat(100);
        let parts = split(&text);
        assert!(
            parts
                .iter()
                .all(|part| part.chars().count() <= REQUEST_CHARS)
        );
        assert_eq!(parts.join(" "), text.trim_end());
    }

    #[test]
    fn huge_words_are_cut() {
        let parts = split(&"a".repeat(450));
        let lengths: Vec<usize> = parts.iter().map(String::len).collect();
        assert_eq!(lengths, [200, 200, 50]);
    }
}

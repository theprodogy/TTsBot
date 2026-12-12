use std::sync::LazyLock;

use regex::Regex;

const MAX_CHARS: usize = 400;

static CODE_BLOCK: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?s)```.*?(```|$)"));
static EMOJI: LazyLock<Regex> = LazyLock::new(|| pattern(r"<a?:(\w+):\d+>"));
static LINK: LazyLock<Regex> = LazyLock::new(|| pattern(r"https?://\S+"));

fn pattern(source: &str) -> Regex {
    Regex::new(source).expect("pattern is valid")
}

pub fn clean(text: &str) -> Option<String> {
    let text = CODE_BLOCK.replace_all(text, " ");
    let text = EMOJI.replace_all(&text, " $1 ");
    let text = LINK.replace_all(&text, " link ");
    let text = text
        .replace('\u{200B}', "")
        .replace(['*', '_', '~', '`', '|', '>', '#', '@'], " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let text: String = text.chars().take(MAX_CHARS).collect();
    text.chars()
        .any(char::is_alphanumeric)
        .then(|| text.trim_end().to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(input: &str, expected: &str) {
        assert_eq!(clean(input).as_deref(), Some(expected));
    }

    #[test]
    fn keeps_plain_text() {
        check("hey, what's up?", "hey, what's up?");
    }

    #[test]
    fn drops_code_blocks() {
        check("look ```let a = 1;``` here", "look here");
        check("look ```never closed", "look");
    }

    #[test]
    fn shortens_emoji_links_and_markdown() {
        check("<:pog:123><a:wave:456>", "pog wave");
        check("see https://example.com/a?b=c now", "see link now");
        check("**hi** @\u{200B}everyone", "hi everyone");
    }

    #[test]
    fn skips_messages_without_words() {
        assert_eq!(clean("?!? ..."), None);
        assert_eq!(clean(""), None);
    }

    #[test]
    fn caps_long_messages_by_character() {
        let cleaned = clean(&"é".repeat(900)).unwrap();
        assert_eq!(cleaned.chars().count(), MAX_CHARS);
    }
}

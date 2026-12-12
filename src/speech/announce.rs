use super::clean;

pub fn announce(names: [&str; 2], text: &str) -> String {
    match names.into_iter().find_map(clean) {
        Some(name) => format!("{name} said: {text}"),
        None => text.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_name_first() {
        assert_eq!(announce(["Alex", "alex99"], "hi"), "Alex said: hi");
    }

    #[test]
    fn falls_back_when_a_name_cannot_be_read() {
        assert_eq!(announce(["★★★", "alex99"], "hi"), "alex99 said: hi");
        assert_eq!(announce(["★★★", "..."], "hi"), "hi");
    }
}

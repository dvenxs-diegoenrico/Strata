//! Small text helpers every panel uses: dates as the chronicle writes them, cut lines and wrapping.
use strata_sim::calendar::DAYS_PER_MONTH;

/// A simulation day as "A1 · M1 · D1".
pub fn date(day: u32) -> String {
    let month = day / DAYS_PER_MONTH;
    format!(
        "A{} · M{} · D{}",
        month / 12 + 1,
        month % 12 + 1,
        day % DAYS_PER_MONTH + 1
    )
}

/// The text cut to `max` characters, with "..." when it was longer.
pub fn shorten(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.into();
    }
    text.chars().take(max.saturating_sub(3)).collect::<String>() + "..."
}

/// The text in lines of at most `width` characters, breaking between words.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// With its first letter in upper case.
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_shortening_and_wrapping() {
        assert_eq!(date(0), "A1 · M1 · D1");
        assert_eq!(date(DAYS_PER_MONTH * 13 + 4), "A2 · M2 · D5");
        assert_eq!(shorten("corto", 10), "corto");
        assert_eq!(shorten("una línea larga", 8), "una l...");
        assert_eq!(
            wrap("uno dos tres cuatro", 8),
            ["uno dos", "tres", "cuatro"]
        );
        assert!(wrap("", 8).is_empty());
    }
}

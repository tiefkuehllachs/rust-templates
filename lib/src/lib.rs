//! {{description}}

/// Splits `text` into words and returns them in title case: the first letter of each word upper
/// case, the rest lower case. Words are separated by any run of whitespace.
///
/// ```
/// assert_eq!({{crate_name}}::title_case("hello   wide WORLD"), "Hello Wide World");
/// ```
#[must_use]
pub fn title_case(text: &str) -> String {
    text.split_whitespace()
        .map(capitalize)
        .collect::<Vec<_>>()
        .join(" ")
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalizes_each_word() {
        assert_eq!(title_case("the quick brown fox"), "The Quick Brown Fox");
    }

    #[test]
    fn lowers_the_rest_of_a_word() {
        assert_eq!(title_case("rUST"), "Rust");
    }

    #[test]
    fn empty_text_gives_empty_string() {
        assert_eq!(title_case("  \t "), "");
    }
}

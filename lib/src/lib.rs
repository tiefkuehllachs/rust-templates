//! {{description}}

/// Splits `text` into words and returns them in title case: the first letter of each word upper
/// case, the rest lower case. Words are separated by any run of whitespace.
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

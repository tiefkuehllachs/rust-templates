//! The logic shared by the app and the command line tool. No UI and no printing here, so both can
//! use it.

/// Returns the greeting both front ends show.
#[must_use]
pub fn greeting(name: &str) -> String {
    let name = name.trim();
    if name.is_empty() {
        "Hello!".to_owned()
    } else {
        format!("Hello, {name}!")
    }
}

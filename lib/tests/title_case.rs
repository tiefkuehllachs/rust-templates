//! Uses the library from outside, the way another crate would.

use {{crate_name}}::title_case;

#[test]
fn works_on_a_sentence_from_outside() {
    assert_eq!(title_case("a library\nfrom outside"), "A Library From Outside");
}

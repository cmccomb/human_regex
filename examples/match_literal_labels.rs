use human_regex::{beginning_of_text, end_of_text, escape_all, or};

fn main() {
    let labels = ["A+B", "release[1]"];

    // Escape each label before combining them so that + and [1] match literally.
    let alternatives = or(&escape_all(&labels));
    let pattern = (beginning_of_text() + alternatives + end_of_text()).to_regex();

    assert!(pattern.is_match("A+B"));
    assert!(pattern.is_match("release[1]"));
    assert!(!pattern.is_match("AAB"));
    assert!(!pattern.is_match("release1"));

    // The anchors require the label to occupy the entire input.
    assert!(!pattern.is_match("prefix A+B"));
    assert!(!pattern.is_match("release[1]-beta"));
}

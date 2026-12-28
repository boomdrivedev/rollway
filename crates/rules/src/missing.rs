//! What a unit's words say is missing: a thing that its agent needs to know
//! and that nobody has said yet. It opens the unit's words, one line for
//! each thing, so each reader of the words has it: the sheet that a member
//! answers, the unit's own page and the brief of its launch.

/// What each line that says what is missing begins with.
pub const MISSING: &str = "Missing: ";

/// `words` read as what they say is missing, and the words after it.
pub fn missing(words: &str) -> (Vec<&str>, &str) {
    let mut found = Vec::new();
    let mut rest = words;
    while let Some(after) = rest.strip_prefix(MISSING) {
        let (line, left) = after.split_once('\n').unwrap_or((after, ""));
        found.push(line.trim());
        rest = left;
    }
    (found, rest)
}

/// `words` opening with each thing of `more` that they do not say is missing
/// already, after those that they do.
pub fn with_missing(more: &[String], words: &str) -> String {
    let (mut all, rest) = missing(words);
    for thing in more.iter().map(|thing| thing.trim()) {
        if !all.contains(&thing) {
            all.push(thing);
        }
    }
    let opened: String = all
        .iter()
        .map(|thing| format!("{MISSING}{thing}\n"))
        .collect();
    format!("{opened}{rest}")
}

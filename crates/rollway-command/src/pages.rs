//! What Rollway's commands fill a page of the family's look with. The look
//! gives each part its color, its mark and its width, and wraps it, so
//! nothing here knows how wide a line is.

use weir_terminal::{Command, Page, Part, Weight, Words};

/// Adds `text` to `page` in `weight`, `inset` columns in: a part for each of
/// its lines, since the look makes the end of a line a space. The indent of
/// a line's own is more of its inset, and an empty line stays empty.
pub(crate) fn add(page: &mut Page, weight: Weight, inset: usize, text: &str) {
    for line in text.lines() {
        let words = line.trim_start();
        if words.is_empty() {
            page.blank();
        } else {
            let own = line.chars().count() - words.chars().count();
            page.push(Words::new(weight, words).inset(inset + own));
        }
    }
}

/// `words` behind `lead`, and each line of them past the first under the
/// start of `lead`'s own words, or nothing where there are none.
pub(crate) fn labelled(lead: &str, words: &str) -> String {
    let own = &lead[..lead.len() - lead.trim_start().len()];
    let lines = words.lines().enumerate();
    let lines = lines.map(|(at, line)| match at {
        0 => format!("{lead}{line}\n"),
        _ => format!("{own}{line}\n"),
    });
    lines.collect()
}

/// A page of `text`, words to read.
pub(crate) fn plain(text: &str) -> Page {
    let mut page = Page::new();
    add(&mut page, Weight::Plain, 0, text);
    page
}

/// A page of the one part `part`.
pub(crate) fn one(part: impl Into<Part>) -> Page {
    let mut page = Page::new();
    page.push(part);
    page
}

/// `command`, which a person copies, behind the words `label`.
pub(crate) fn command(label: &str, command: &str) -> Command {
    Command::new(label, pieces(command)).label_weight(Weight::Plain)
}

/// `one` and then `other`, the command that `label` names, behind a comma. The
/// comma stands behind `one` also where `other` starts the next line.
pub(crate) fn or(one: Command, label: &str, other: &str) -> Command {
    let comma: [&str; 0] = [];
    one.and(",", comma).and(label, pieces(other))
}

/// `command`, as a shell reads it, in the pieces between which a line can
/// break: at each space that no quote holds and no backslash keeps.
pub(crate) fn pieces(command: &str) -> Vec<String> {
    let mut pieces = Vec::new();
    let mut piece = String::new();
    let mut quote = None;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (None, ' ') => {
                pieces.push(std::mem::take(&mut piece));
                continue;
            }
            (None, '\'' | '"') => quote = Some(c),
            (Some(open), c) if open == c => quote = None,
            (None | Some('"'), '\\') => {
                piece.push(c);
                piece.extend(chars.next());
                continue;
            }
            _ => {}
        }
        piece.push(c);
    }
    pieces.push(piece);
    pieces.retain(|piece| !piece.is_empty());
    pieces
}

#[cfg(test)]
mod tests {
    use weir_terminal::Look;

    use super::*;

    /// A command breaks at the spaces outside its quotes alone, so each
    /// quoted value stays whole, and its lines joined are the command again.
    #[test]
    fn a_command_breaks_outside_its_quotes() {
        for (whole, expected) in [
            ("rollway plan", &["rollway", "plan"][..]),
            (
                "flume retry change--tidy --words \"<your answer>\" --repository '/a b/it'\\''s c'",
                &[
                    "flume",
                    "retry",
                    "change--tidy",
                    "--words",
                    "\"<your answer>\"",
                    "--repository",
                    "'/a b/it'\\''s c'",
                ],
            ),
            (
                "sh -c \"$(flume status | jq -r '.a b')\" x\\ y",
                &["sh", "-c", "\"$(flume status | jq -r '.a b')\"", "x\\ y"],
            ),
            ("say \"a \\\" b\"  now", &["say", "\"a \\\" b\"", "now"]),
        ] {
            assert_eq!(pieces(whole), expected, "{whole}");
        }
        let long = "flume retry change--greeting --stage code#1/agent --words \"<your answer>\" --repository '/clones/a kit'";
        let page = one(command("", long));
        let shown = page.render(&Look::plain(40));
        assert!(shown.lines().count() > 2, "{shown}");
        assert!(shown.contains("\"<your answer>\""), "{shown}");
        let joined: Vec<&str> = shown
            .lines()
            .map(|line| line.trim().trim_end_matches(" \\"))
            .collect();
        assert_eq!(joined.join(" "), long);
    }

    /// Each line of a text is a part of its own, with its indent, and an
    /// empty one stays.
    #[test]
    fn a_text_of_several_lines() {
        let shown = plain("a head:\n  under it\n\nthe end\n").render(&Look::plain(40));
        assert_eq!(shown, " a head:\n   under it\n\n the end\n");
    }
}

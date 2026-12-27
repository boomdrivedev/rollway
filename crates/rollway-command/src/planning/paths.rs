//! Whether two paths of a repository touch: one file, a folder and what is
//! in it, or a pattern and a file that it matches.

/// Whether a change at `one` and a change at `other` can touch one file.
pub fn shares(one: &str, other: &str) -> bool {
    let (one, other) = (segments(one), segments(other));
    touches(&one, &other)
}

/// `path` by its segments, with no `./` before it and no `/` after it.
fn segments(path: &str) -> Vec<&str> {
    path.split('/')
        .filter(|part| !part.is_empty() && *part != ".")
        .collect()
}

fn touches(one: &[&str], other: &[&str]) -> bool {
    match (one.split_first(), other.split_first()) {
        // A folder holds what is under it.
        (None, _) | (_, None) => true,
        (Some((&"**", rest)), Some((_, past))) => {
            touches(rest, other) || !past.is_empty() && touches(one, past)
        }
        (Some((_, past)), Some((&"**", rest))) => {
            touches(one, rest) || !past.is_empty() && touches(past, other)
        }
        (Some((a, one)), Some((b, other))) => {
            (matches(a, b) || matches(b, a)) && touches(one, other)
        }
    }
}

/// Whether the segment `pattern`, in which `*` stands for any characters,
/// matches `name`.
fn matches(pattern: &str, name: &str) -> bool {
    let Some((before, after)) = pattern.split_once('*') else {
        return pattern == name;
    };
    let Some(rest) = name.strip_prefix(before) else {
        return false;
    };
    (0..=rest.len())
        .filter(|at| rest.is_char_boundary(*at))
        .any(|at| matches(after, &rest[at..]))
}

#[cfg(test)]
mod tests {
    use super::shares;

    #[test]
    fn paths_that_touch() {
        for (one, other) in [
            ("src/cart.sh", "src/cart.sh"),
            ("./src/cart.sh", "src/cart.sh"),
            ("src/", "src/cart.sh"),
            ("src/**", "src/a/b.sh"),
            ("**/b.sh", "src/a/b.sh"),
            ("src/*.sh", "src/cart.sh"),
        ] {
            assert!(shares(one, other), "{one} {other}");
            assert!(shares(other, one), "{other} {one}");
        }
        for (one, other) in [
            ("src/cart.sh", "src/cart.sh.bak"),
            ("src/cart", "src/carts/a.sh"),
            ("src/*.sh", "src/cart.md"),
            ("docs/**", "src/a.md"),
            ("**/b.sh", "src/a/c.sh"),
        ] {
            assert!(!shares(one, other), "{one} {other}");
            assert!(!shares(other, one), "{other} {one}");
        }
    }
}

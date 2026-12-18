//! Tiny text helpers for trying throng.

/// Split a line into words on spaces.
pub fn words(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    for (i, c) in line.char_indices() {
        if c == ' ' {
            if i > start {
                out.push(&line[start..i]);
            }
            start = i + 1;
        }
    }
    if start < line.len() {
        out.push(&line[start..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_spaces() {
        assert_eq!(words("a b"), vec!["a", "b"]);
    }

    #[test]
    fn empty_line() {
        assert!(words("").is_empty());
    }
}

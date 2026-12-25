//! The case files that `refdoom gen` writes: one directive per line.

/// The non-empty, non-comment lines of a case, trimmed on the right.
#[derive(Debug, Clone, Default)]
pub struct Case {
    pub lines: Vec<String>,
}

impl Case {
    pub fn parse(text: &str) -> Case {
        let lines = text
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_owned)
            .collect();
        Case { lines }
    }

    /// The rest of the first line that starts with `word`, if there is one.
    pub fn first(&self, word: &str) -> Option<&str> {
        self.lines
            .iter()
            .find_map(|l| l.strip_prefix(word).and_then(|r| r.strip_prefix(' ')))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_comments_and_finds_directives() {
        let c = Case::parse("# play\niwad doom1\n\ntics 400  \n");
        assert_eq!(c.lines.len(), 2);
        assert_eq!(c.first("iwad"), Some("doom1"));
        assert_eq!(c.first("tics"), Some("400"));
        assert_eq!(c.first("demo"), None);
    }
}

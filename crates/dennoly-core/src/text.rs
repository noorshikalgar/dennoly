//! Labels (category, bill, list item and merchant names) and free-text notes.

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TextError {
    #[error("the name cannot be empty")]
    Empty,
    #[error("the name is too long (at most {0} characters)")]
    TooLong(usize),
    #[error("the text contains characters that are not allowed")]
    Control,
}

/// A short name: trimmed, inner whitespace collapsed, 1–`max` characters,
/// no control characters.
pub fn clean_label(raw: &str, max: usize) -> Result<String, TextError> {
    let label = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if label.is_empty() {
        return Err(TextError::Empty);
    }
    if label.chars().count() > max {
        return Err(TextError::TooLong(max));
    }
    if label.chars().any(char::is_control) {
        return Err(TextError::Control);
    }
    Ok(label)
}

/// An optional note: trimmed, at most `max` characters; newlines and tabs
/// are allowed, other control characters are not. Empty means none.
pub fn clean_note(raw: Option<&str>, max: usize) -> Result<Option<String>, TextError> {
    let Some(note) = raw.map(str::trim).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };
    // Windows line breaks first, so "\r" is not taken for a control character.
    let note = note.replace("\r\n", "\n");
    if note.chars().count() > max {
        return Err(TextError::TooLong(max));
    }
    if note.chars().any(|c| c.is_control() && c != '\n' && c != '\t') {
        return Err(TextError::Control);
    }
    Ok(Some(note))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        assert_eq!(clean_label("  Mobile   recharge ", 40).unwrap(), "Mobile recharge");
        assert_eq!(clean_label("दूध", 40).unwrap(), "दूध");
        assert_eq!(clean_label("   ", 40), Err(TextError::Empty));
        assert_eq!(clean_label("abcdef", 5), Err(TextError::TooLong(5)));
        assert_eq!(clean_label("a\u{7}b", 40), Err(TextError::Control));
    }

    #[test]
    fn notes() {
        assert_eq!(clean_note(None, 10).unwrap(), None);
        assert_eq!(clean_note(Some("   "), 10).unwrap(), None);
        assert_eq!(clean_note(Some(" two\r\nlines "), 20).unwrap().unwrap(), "two\nlines");
        assert!(clean_note(Some("x\u{0}"), 20).is_err());
        assert!(clean_note(Some("abcdefghijk"), 10).is_err());
    }
}

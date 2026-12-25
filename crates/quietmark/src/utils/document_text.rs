//! The text of a document as it is read, rather than as it is stored.

/// `source` without the byte order mark some editors start a file with.
///
/// The mark is no part of the text, but Markdown takes it for the first
/// character of the first line: a heading there, a table or the front matter
/// would come out as a plain paragraph.
pub fn without_byte_order_mark(mut source: String) -> String {
    if source.starts_with('\u{feff}') {
        source.remove(0);
    }
    source
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_mark_at_the_very_start_goes() {
        let read = |source: &str| without_byte_order_mark(source.to_string());

        assert_eq!(read("\u{feff}# Title\n"), "# Title\n");
        assert_eq!(read("# Title\n"), "# Title\n");
        assert_eq!(read("a\u{feff}b"), "a\u{feff}b");
        assert_eq!(read(""), "");
    }
}

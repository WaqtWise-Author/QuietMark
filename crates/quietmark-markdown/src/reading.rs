//! Reading load of a document, measured in English words, code lines and figures.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ReadingBlock {
    /// One-based source line where the top-level block begins.
    pub line: u32,
    pub words: u32,
    pub code_lines: u32,
    pub figures: u32,
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReadingProfile {
    pub blocks: Vec<ReadingBlock>,
}
/// Whitespace-delimited words containing at least one English letter or digit.
pub fn count_text(text: impl AsRef<str>) -> u32 {
    u32::try_from(
        text.as_ref()
            .split_whitespace()
            .filter(|word| word.chars().any(|c| c.is_ascii_alphanumeric()))
            .count(),
    )
    .unwrap_or(u32::MAX)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_words_include_contractions_numbers_and_inline_punctuation() {
        assert_eq!(count_text("The quick brown fox jumps."), 5);
        assert_eq!(count_text("don't stop — 3,400 words"), 4);
        assert_eq!(count_text("   \n\t"), 0);
        assert_eq!(count_text("— + = 😀"), 0);
    }
}

use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug)]
pub struct CharIndex {
    /// Byte offset of every char start.
    ///
    /// Includes a sentinel at the end:
    /// text.len()
    char_starts: Vec<usize>,

    /// Char index of every line start.
    ///
    /// line_starts[0] == 0
    line_starts: Vec<usize>,
}

impl CharIndex {
    pub fn new(text: &str) -> Self {
        let mut char_starts = Vec::new();
        let mut line_starts = vec![0];

        let mut char_idx = 0;

        for (byte_idx, ch) in text.char_indices() {
            char_starts.push(byte_idx);

            if ch == '\n' || ch == '\r'{
                line_starts.push(char_idx + 1);
            }

            char_idx += 1;
        }

        // Sentinel
        char_starts.push(text.len());

        Self {
            char_starts,
            line_starts,
        }
    }

    /// Total char count
    pub fn char_len(&self) -> usize {
        self.char_starts.len() - 1
    }

    /// Char index -> byte offset
    pub fn char_to_byte(&self, char_idx: usize) -> usize {
        self.char_starts[char_idx]
    }

    /// Byte offset -> char index
    pub fn byte_to_char(&self, byte: usize) -> usize {
        self.char_starts
            .partition_point(|&x| x <= byte)
            .saturating_sub(1)
    }

    /// Char index -> line/column
    pub fn char_to_position(&self, char_idx: usize) -> Position {
        let line = self
            .line_starts
            .partition_point(|&x| x <= char_idx)
            .saturating_sub(1);

        let line_start = self.line_starts[line];

        Position {
            line,
            column: char_idx - line_start,
        }
    }

    /// Byte offset -> line/column
    pub fn byte_to_position(&self, byte: usize) -> Position {
        let char_idx = self.byte_to_char(byte);
        self.char_to_position(char_idx)
    }

    /// Line/column -> char index
    pub fn position_to_char(&self, pos: Position) -> usize {
        self.line_starts[pos.line] + pos.column
    }

    /// Line/column -> byte offset
    pub fn position_to_byte(&self, pos: Position) -> usize {
        let char_idx = self.position_to_char(pos);
        self.char_to_byte(char_idx)
    }

    /// Char range of a line
    pub fn line_range(&self, line: usize) -> Range<usize> {
        let start = self.line_starts[line];

        let end = self
            .line_starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.char_len());

        start..end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> &'static str {
        "hello\n∪ world\n👨‍👩‍👧‍👦 test"
    }

    #[test]
    fn char_count() {
        let idx = CharIndex::new(sample());

        // Family emoji expands into multiple Unicode scalars
        assert!(idx.char_len() > 21);
    }

    #[test]
    fn byte_to_char_basic() {
        let idx = CharIndex::new(sample());

        let byte = sample().find('∪').unwrap();

        let char_idx = idx.byte_to_char(byte);

        let pos = idx.char_to_position(char_idx);

        assert_eq!(pos.line, 1);
        assert_eq!(pos.column, 0);
    }

    #[test]
    fn char_to_byte_roundtrip() {
        let idx = CharIndex::new(sample());

        for c in 0..idx.char_len() {
            let byte = idx.char_to_byte(c);
            let c2 = idx.byte_to_char(byte);

            assert_eq!(c, c2);
        }
    }

    #[test]
    fn position_to_byte_roundtrip() {
        let idx = CharIndex::new(sample());

        let positions = [
            Position { line: 0, column: 0 },
            Position { line: 0, column: 5 },
            Position { line: 1, column: 0 },
            Position { line: 1, column: 3 },
        ];

        for pos in positions {
            let byte = idx.position_to_byte(pos);
            let pos2 = idx.byte_to_position(byte);

            assert_eq!(pos, pos2);
        }
    }

    #[test]
    fn line_ranges() {
        let idx = CharIndex::new(sample());

        assert_eq!(idx.line_range(0), 0..6);
    }

    #[test]
    fn newline_starts_next_line() {
        let idx = CharIndex::new(sample());

        let newline_byte = sample().find('\n').unwrap();

        let pos = idx.byte_to_position(newline_byte);

        assert_eq!(
            pos,
            Position {
                line: 0,
                column: 5,
            }
        );

        let next_pos = idx.byte_to_position(newline_byte + 1);

        assert_eq!(
            next_pos,
            Position {
                line: 1,
                column: 0,
            }
        );
    }

    #[test]
    fn unicode_operator_columns_are_correct() {
        let text = "_..78  ∪  _..= - 90;";
        let idx = CharIndex::new(text);

        let union_byte = text.find('∪').unwrap();

        let pos = idx.byte_to_position(union_byte);

        assert_eq!(
            pos,
            Position {
                line: 0,
                column: 7,
            }
        );
    }

    #[test]
    fn family_emoji_uses_multiple_chars() {
        let text = "👨‍👩‍👧‍👦";
        let idx = CharIndex::new(text);

        // ZWJ emoji sequence is multiple Unicode scalars
        assert!(idx.char_len() > 1);
    }
}
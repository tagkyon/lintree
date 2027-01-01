use unicode_segmentation::UnicodeSegmentation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug)]
pub struct GraphemeIndex {
    /// Byte offset of every grapheme start.
    ///
    /// Includes a sentinel at the end:
    /// text.len()
    grapheme_starts: Vec<usize>,

    /// Grapheme index of every line start.
    ///
    /// line_starts[0] == 0
    line_starts: Vec<usize>,
}

impl GraphemeIndex {
    pub fn new(text: &str) -> Self {
        let mut grapheme_starts = Vec::new();
        let mut line_starts = vec![0];

        let mut grapheme_idx = 0;

        for (byte_idx, grapheme) in text.grapheme_indices(true) {
            grapheme_starts.push(byte_idx);

            if grapheme == "\n" {
                line_starts.push(grapheme_idx + 1);
            }

            grapheme_idx += 1;
        }

        // Sentinel for easier slicing/ranges
        grapheme_starts.push(text.len());

        Self {
            grapheme_starts,
            line_starts,
        }
    }

    /// Total grapheme count
    pub fn grapheme_len(&self) -> usize {
        self.grapheme_starts.len() - 1
    }

    /// Grapheme index -> byte offset
    pub fn grapheme_to_byte(&self, grapheme_idx: usize) -> usize {
        self.grapheme_starts[grapheme_idx]
    }

    /// Byte offset -> grapheme index
    pub fn byte_to_grapheme(&self, byte: usize) -> usize {
        self.grapheme_starts
            .partition_point(|&x| x <= byte)
            .saturating_sub(1)
    }

    /// Grapheme index -> line/column
    pub fn grapheme_to_position(&self, grapheme_idx: usize) -> Position {
        let line = self
            .line_starts
            .partition_point(|&x| x <= grapheme_idx)
            .saturating_sub(1);

        let line_start = self.line_starts[line];

        Position {
            line,
            column: grapheme_idx - line_start,
        }
    }

    /// Byte offset -> line/column
    pub fn byte_to_position(&self, byte: usize) -> Position {
        let grapheme = self.byte_to_grapheme(byte);
        self.grapheme_to_position(grapheme)
    }

    /// Line/column -> grapheme index
    pub fn position_to_grapheme(&self, pos: Position) -> usize {
        self.line_starts[pos.line] + pos.column
    }

    /// Line/column -> byte offset
    pub fn position_to_byte(&self, pos: Position) -> usize {
        let grapheme = self.position_to_grapheme(pos);
        self.grapheme_to_byte(grapheme)
    }

    /// Returns the grapheme range of a line.
    pub fn line_range(&self, line: usize) -> std::ops::Range<usize> {
        let start = self.line_starts[line];

        let end = self
            .line_starts
            .get(line + 1)
            .copied()
            .unwrap_or(self.grapheme_len());

        start..end
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> &'static str {
        "hello\n∪ world\n👨‍👩‍👧‍👦 test"
    }
    fn sample2() -> &'static str {
        "         ^"
    }

    #[test]
    fn grapheme_count() {
        println!("cccc {}", "hello ∪ w".chars().count());
        println!("cccc {}", "        ^".chars().count());

        println!("cccc {}", "hello\n∪ world\n👨‍👩‍👧‍👦 test".chars().count());

        let idx = GraphemeIndex::new(sample());

        // "👨‍👩‍👧‍👦" counts as ONE grapheme
        assert_eq!(idx.grapheme_len(), 20);
        let idx = GraphemeIndex::new(sample2());
        assert_eq!(idx.grapheme_len(), 10);

    }

    #[test]
    fn byte_to_grapheme_basic() {
        let idx = GraphemeIndex::new(sample());

        let byte = sample().find('∪').unwrap();

        let grapheme = idx.byte_to_grapheme(byte);

        let pos = idx.grapheme_to_position(grapheme);

        assert_eq!(pos.line, 1);
        assert_eq!(pos.column, 0);
    }

    #[test]
    fn grapheme_to_byte_roundtrip() {
        let idx = GraphemeIndex::new(sample());

        for g in 0..idx.grapheme_len() {
            let byte = idx.grapheme_to_byte(g);
            let g2 = idx.byte_to_grapheme(byte);

            assert_eq!(g, g2);
        }
    }

    #[test]
    fn position_to_byte_roundtrip() {
        let idx = GraphemeIndex::new(sample());

        let positions = [
            Position { line: 0, column: 0 },
            Position { line: 0, column: 5 },
            Position { line: 1, column: 0 },
            Position { line: 1, column: 3 },
            Position { line: 2, column: 0 },
            Position { line: 2, column: 2 },
        ];

        for pos in positions {
            let byte = idx.position_to_byte(pos);
            let pos2 = idx.byte_to_position(byte);

            assert_eq!(pos, pos2);
        }
    }

    #[test]
    fn line_ranges() {
        let idx = GraphemeIndex::new(sample());

        assert_eq!(idx.line_range(0), 0..6);

        // "∪ world\n"
        assert_eq!(idx.line_range(1), 6..14);

        // "👨‍👩‍👧‍👦 test"
        assert_eq!(idx.line_range(2), 14..20);
    }

    #[test]
    fn family_emoji_is_single_column() {
        let idx = GraphemeIndex::new(sample());

        let pos = Position {
            line: 2,
            column: 0,
        };

        let byte = idx.position_to_byte(pos);

        let grapheme = idx.byte_to_grapheme(byte);

        let next = idx.grapheme_to_position(grapheme + 1);

        // advancing one grapheme advances one visual column
        assert_eq!(next.line, 2);
        assert_eq!(next.column, 1);
    }

    #[test]
    fn newline_starts_next_line() {
        let idx = GraphemeIndex::new(sample());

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
        let idx = GraphemeIndex::new(text);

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
}
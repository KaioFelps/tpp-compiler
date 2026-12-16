use crate::token::Token;

/// Lightweight reference to a literal value from the source-code.
#[derive(Debug, Clone)]
pub struct Span {
    /// The line it is in the source-code
    line: usize,
    /// The column (in the line) it is in the source-code
    col: usize,
    /// The index the value begins in the source-code string
    value_begin_byte_pos: usize,
    /// The length of the value of this span
    length: usize,
}

impl From<Token<'_>> for Span {
    fn from(value: Token) -> Self {
        Self {
            col: value.col_number(),
            line: value.line_number(),
            length: value.value().len(),
            value_begin_byte_pos: value.value_begin_pos(),
        }
    }
}

impl Span {
    fn get_line(&self) -> usize {
        self.line
    }

    fn get_col(&self) -> usize {
        self.col
    }

    fn get_value_begin_byte_pos(&self) -> usize {
        self.value_begin_byte_pos
    }

    fn get_length(&self) -> usize {
        self.length
    }

    fn slice<'a>(&'a self, source_code: &'a String) -> &'a str {
        &source_code[self.value_begin_byte_pos..self.length]
    }

    fn merge(self, other_span: Span) -> Span {
        let (former, latter) = if self.line <= other_span.line {
            (self, other_span)
        } else {
            (other_span, self)
        };

        Span {
            col: former.col,
            line: former.line,
            value_begin_byte_pos: former.value_begin_byte_pos,
            length: former.length + latter.length,
        }
    }
}

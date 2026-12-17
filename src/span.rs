use crate::{parser::CstNode, token::Token};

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

impl From<&Token<'_>> for Span {
    fn from(value: &Token) -> Self {
        Self {
            col: value.col_number(),
            line: value.line_number(),
            length: value.value().len(),
            value_begin_byte_pos: value.value_begin_pos(),
        }
    }
}

impl From<&CstNode<'_>> for Span {
    fn from(node: &CstNode<'_>) -> Self {
        // The span of a node goes from the first token of it until the last one, since it
        // must englobe the whole code snippet that originated that node subtree.

        if let Some(first) = node.get_first_token()
            && let Some(last) = node.get_last_token()
        {
            let first: Span = first.into();
            return first.merge(last.into());
        }

        Span::dummy()
    }
}

impl Span {
    pub fn dummy() -> Self {
        Self {
            col: 1,
            line: 1,
            length: 0,
            value_begin_byte_pos: 0,
        }
    }

    pub fn new(col: usize, line: usize, length: usize, value_begin_byte_pos: usize) -> Self {
        Self {
            col,
            length,
            line,
            value_begin_byte_pos,
        }
    }

    pub fn get_line(&self) -> usize {
        self.line
    }

    pub fn get_col(&self) -> usize {
        self.col
    }

    pub fn get_value_begin_byte_pos(&self) -> usize {
        self.value_begin_byte_pos
    }

    pub fn slice<'b>(&self, source_code: &'b str) -> &'b str {
        let end = self.value_begin_byte_pos + self.length;
        &source_code[self.value_begin_byte_pos..end]
    }

    pub fn merge(self, other_span: Span) -> Span {
        let (former, latter) = if self.value_begin_byte_pos <= other_span.value_begin_byte_pos {
            (self, other_span)
        } else {
            (other_span, self)
        };

        let end = (former.value_begin_byte_pos + former.length).max(latter.value_begin_byte_pos + latter.length);

        Span {
            col: former.col,
            line: former.line,
            value_begin_byte_pos: former.value_begin_byte_pos,
            length: end - former.value_begin_byte_pos,
        }
    }
}

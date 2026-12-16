use crate::{
    errors::{TppCompilerError, TppCompilerErrorsBag},
    semantic::symbols::{SymTableId, SymbolTable},
    span::Span,
};

mod ast;
mod symbols;

pub struct SemanticAnalyser {
    master_vec: Vec<SymbolTable>,
    errors_bag: TppCompilerErrorsBag,
    /// Whether the errors should have `force_key` option enabled.
    force_error_key: bool,
    source_code_file: String,
}

impl SemanticAnalyser {
    pub fn new(force_error_key: bool, source_code_file: String) -> Self {
        Self {
            master_vec: vec![SymbolTable::new()],
            errors_bag: TppCompilerErrorsBag::new(),
            force_error_key,
            source_code_file,
        }
    }

    pub fn get_symbols_table_mut(&mut self, id: SymTableId) -> Option<&mut SymbolTable> {
        self.master_vec.get_mut(id.0 as usize)
    }

    pub fn emit_error(&mut self, error: TppCompilerError) {
        self.errors_bag.append_error(error);
    }

    pub fn generate_error<T: ToString>(&self, key: T, span: Option<Span>) -> TppCompilerError {
        TppCompilerError::new_semantic(key, self.force_error_key, self.source_code_file.clone(), span, None)
    }
}

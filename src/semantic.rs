use crate::semantic::symbols::{SymTableId, SymbolTable};

mod ast;
mod span;
mod symbols;

pub struct SemanticAnalyser {
    master_vec: Vec<SymbolTable>,
}

impl SemanticAnalyser {
    pub fn new() -> Self {
        Self {
            master_vec: vec![SymbolTable::new()],
        }
    }

    pub fn get_symbols_table_mut(&mut self, id: SymTableId) -> Option<&mut SymbolTable> {
        self.master_vec.get_mut(id.0 as usize)
    }
}

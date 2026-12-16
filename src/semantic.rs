use log::error;

use crate::{
    errors::{TppCompilerError, TppCompilerErrorsBag},
    semantic::{
        ast::DataType,
        symbols::{SymTableId, SymbolEntry, SymbolId, SymbolTable},
    },
    span::Span,
};

mod ast;
mod symbols;

pub struct SemanticAnalyser {
    master_vec: Vec<SymbolTable>,
    /// The chain of scopes currently being visited; the last one is the innermost one.
    /// The first element is always the global scope (`master_vec[0]`).
    ///
    /// It's used to avoid infinite recursion of scopes.
    scope_stack: Vec<SymTableId>,
    errors_bag: TppCompilerErrorsBag,
    /// Whether the errors should have `force_key` option enabled.
    force_error_key: bool,
    source_code_file: String,
}

impl SemanticAnalyser {
    pub fn new(force_error_key: bool, source_code_file: String) -> Self {
        Self {
            master_vec: vec![SymbolTable::new()],
            scope_stack: vec![SymTableId(0)],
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

    fn current_scope(&self) -> SymTableId {
        self.scope_stack
            .last()
            .cloned()
            .expect("Error: the global scope should never be popped and thus the scope_stack should never be empty.")
    }

    fn new_table(&mut self) -> SymTableId {
        let id = SymTableId(self.master_vec.len() as u32);
        self.master_vec.push(SymbolTable::new_child_of(self.current_scope()));
        id
    }

    /// Creates a new scope nested in the current one and enters it.
    pub fn enter_scope(&mut self) -> SymTableId {
        let id = self.new_table();
        self.scope_stack.push(id.clone());
        id
    }

    /// Enters a scope that already exists (e.g., the one that [`declare_function`](Self::declare_function) created).
    pub fn push_scope(&mut self, id: SymTableId) {
        self.scope_stack.push(id);
    }

    /// Leaves the innermost scope. (I.e., goes one scope up.)
    pub fn exit_scope(&mut self) {
        if self.scope_stack.len() <= 1 {
            error!("[Semantic Analyser :: exit_scope] tentou sair do escopo global, mas isso não deveria acontecer.");
            return;
        }

        self.scope_stack.pop();
    }

    /// Declares a variable (or parameter) in the current scope.
    pub fn declare_variable(&mut self, name: &str, decl_span: Span, d_type: &DataType, initialized: bool) -> SymbolId {
        let id = SymbolId::new();
        let entry = SymbolEntry::Variable {
            id: id.clone(),
            name: name.to_owned(),
            d_type: d_type.clone(),
            initialized,
            reachable: false,
            dimensions: dimensions_of(d_type),
            init_span: if initialized { decl_span.clone() } else { Span::dummy() },
            decl_span,
        };
        let scope = self.current_scope().into_index();
        self.master_vec[scope].insert(entry);
        id
    }

    /// Declares a function in the current scope and creates the scope
    /// of its parameters and body (without entering it).
    pub fn declare_function(&mut self, name: &str, def_span: Span, return_type: &DataType) -> (SymbolId, SymTableId) {
        let id = SymbolId::new();
        let symbol_table = self.new_table();
        let entry = SymbolEntry::Function {
            id: id.clone(),
            name: name.to_owned(),
            return_type: return_type.clone(),
            symbol_table,
            reachable: false,
            referenced_symbols: Vec::new(),
            def_span,
        };
        let scope = self.current_scope();
        self.master_vec[scope.0 as usize].insert(entry);
        (id, symbol_table)
    }

    // todo: rename to resolve_symbol
    /// Finds the symbol (variable or function) the name refers to from the current
    /// scope or bubbling up until the global one.
    pub fn resolve(&self, name: &str) -> Option<SymbolId> {
        let mut scope = Some(self.current_scope());
        while let Some(id) = scope {
            let table = &self.master_vec[id.0 as usize];
            if let Some(symbol) = table.lookup(name) {
                return Some(symbol);
            }
            scope = table.parent();
        }
        None
    }
}

fn dimensions_of(d_type: &DataType) -> Vec<usize> {
    match d_type {
        DataType::ArrayOf(inner, len) => {
            let mut dims = vec![len.unwrap_or(0)];
            dims.extend(dimensions_of(inner));
            dims
        }
        DataType::Tuple(types) => vec![types.len()],
        _ => vec![1],
    }
}

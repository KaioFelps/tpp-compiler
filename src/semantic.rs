use log::{debug, error};

use crate::{
    errors::{TppCompilerError, TppCompilerErrorsBag},
    parser::CstNode,
    semantic::{
        ast::{DataType, Program, tree_shake},
        symbols::{SymTableId, SymbolEntry, SymbolId, SymbolTable},
    },
    span::Span,
};

pub mod ast;
mod rules;
pub mod symbols;

#[derive(Debug)]
pub enum AnalysisOutput {
    Success(Program, Vec<SymbolTable>),
    PartialFailure(Program, Vec<SymbolTable>, TppCompilerErrorsBag),
    Failure(TppCompilerErrorsBag),
}

pub struct SemanticAnalyser<'this> {
    master_vec: Vec<SymbolTable>,
    /// The chain of scopes currently being visited; the last one is the innermost one.
    /// The first element is always the global scope (`master_vec[0]`).
    ///
    /// It's used to avoid infinite recursion of scopes.
    scope_stack: Vec<SymTableId>,
    errors_bag: TppCompilerErrorsBag,
    /// Whether the errors should have `force_key` option enabled.
    force_error_key: bool,
    source_code_file: &'this str,
    source_code: &'this str,
    /// Function whose body is being processed.
    ///
    /// ## Note
    /// This is used to track the processing of `referenced_symbols` from functions.
    pub(crate) current_function: Option<SymbolId>,
    /// Whether a target is being written (i.e., if the lefthand of an attribution or the target of some
    /// statement is being lowered at the moment).
    pub(crate) in_write_target: bool,
}

impl<'this> SemanticAnalyser<'this> {
    pub fn new(force_error_key: bool, source_code: &'this str, source_code_file: &'this str) -> Self {
        Self {
            master_vec: vec![SymbolTable::new()],
            scope_stack: vec![SymTableId(0)],
            errors_bag: TppCompilerErrorsBag::new(),
            force_error_key,
            source_code_file,
            source_code,
            current_function: None,
            in_write_target: false,
        }
    }

    /// Tries to tree-shake the `cst_root` into an AST and perform semantic checks over it.
    pub fn analyse(mut self, cst_root: CstNode<'_>) -> AnalysisOutput {
        let program = match tree_shake(&mut self, cst_root) {
            Ok(program) => program,
            Err(err) => {
                self.emit_error(err);
                return AnalysisOutput::Failure(self.errors_bag);
            }
        };

        run_semantic_rules(
            &program,
            &self.master_vec,
            self.source_code,
            self.source_code_file,
            self.force_error_key,
            &mut self.errors_bag,
        );

        if !self.errors_bag.is_empty() {
            return AnalysisOutput::PartialFailure(program, self.master_vec, self.errors_bag);
        }

        AnalysisOutput::Success(program, self.master_vec)
    }

    pub(crate) fn emit_error(&mut self, error: TppCompilerError) {
        self.errors_bag.append_error(error);
    }

    pub(crate) fn generate_error<T: ToString>(&self, key: T, span: Option<Span>) -> TppCompilerError {
        TppCompilerError::new_semantic(key, self.force_error_key, self.source_code_file.to_string(), span, None)
    }

    pub(crate) fn generate_unexpected_err(&self, node: &CstNode<'_>) -> TppCompilerError {
        let node_span = node.into();
        self.generate_error("ERR-SEM-INESPERADO", Some(node_span))
    }

    pub(crate) fn current_scope(&self) -> SymTableId {
        self.scope_stack
            .last()
            .cloned()
            .expect("Error: the global scope should never be popped and thus the scope_stack should never be empty.")
    }

    pub(crate) fn new_table(&mut self) -> SymTableId {
        let id = SymTableId(self.master_vec.len() as u32);
        self.master_vec.push(SymbolTable::new_child_of(self.current_scope()));
        id
    }

    /// Creates a new scope nested in the current one and enters it.
    pub(crate) fn enter_new_scope(&mut self) -> SymTableId {
        let id = self.new_table();
        self.scope_stack.push(id);
        id
    }

    /// Enters a scope that already exists (e.g., the one that [`declare_function`](Self::declare_function) created).
    pub(crate) fn enter_existing_scope(&mut self, id: SymTableId) {
        self.scope_stack.push(id);
    }

    /// Leaves the innermost scope. (I.e., goes one scope up.)
    pub(crate) fn exit_current_scope(&mut self) {
        if self.scope_stack.len() <= 1 {
            error!("[Semantic Analyser :: exit_scope] tentou sair do escopo global, mas isso não deveria acontecer.");
            return;
        }

        self.scope_stack.pop();
    }

    /// Declares a variable (or parameter) in the current scope (symbol table).
    pub(crate) fn declare_variable(
        &mut self,
        name: &str,
        decl_span: Span,
        d_type: &DataType,
        initialized: bool,
    ) -> SymbolId {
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
    pub(crate) fn declare_function(
        &mut self,
        name: &str,
        def_span: Span,
        return_type: &DataType,
    ) -> (SymbolId, SymTableId) {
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
        self.master_vec[scope.into_index()].insert(entry);
        (id, symbol_table)
    }

    // todo: rename to resolve_symbol
    /// Finds the symbol (variable or function) the name refers to from the current
    /// scope or bubbling up until the global one.
    pub(crate) fn resolve(&self, name: &str) -> Option<SymbolId> {
        let mut scope = Some(self.current_scope());
        while let Some(id) = scope {
            let table = &self.master_vec[id.into_index()];
            if let Some(symbol) = table.lookup(name) {
                return Some(symbol);
            }
            scope = table.parent();
        }
        None
    }

    /// Registers that the current function referred to `sym_id`.
    pub(crate) fn record_reference(&mut self, sym_id: &SymbolId) {
        let Some(func_id) = self.current_function.clone() else {
            return;
        };

        // functions are always stored in the global scope
        if let Some(SymbolEntry::Function { referenced_symbols, .. }) = self.master_vec[0].get_mut(func_id)
            && !referenced_symbols.contains(sym_id)
        {
            referenced_symbols.push(sym_id.clone());
        }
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

fn run_semantic_rules(
    program: &Program,
    symbol_tables: &[SymbolTable],
    source_code: &str,
    source_code_file: &str,
    force_error_key: bool,
    errors_bag: &mut TppCompilerErrorsBag,
) {
    let mut ctx = rules::RuleContext {
        errors_bag,
        source_code,
        source_code_file,
        force_error_key,
        symbol_tables,
    };

    for (name, rule) in rules::get_semantic_rules() {
        debug!("[SemanticAnalyser] Rodando o validador de regra semântica \"{name}\".",);
        rule(&mut ctx, program);
    }

    ctx.errors_bag.sort_by_span();
}

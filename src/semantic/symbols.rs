use std::{
    cell::RefCell,
    collections::HashMap,
    sync::atomic::{AtomicU32, Ordering},
};

#[allow(unused)]
use crate::semantic::SemanticAnalyser;
use crate::{semantic::ast::DataType, span::Span};

// must start at 1 because this is the first ID to ever exist
static SYMBOL_TABLES_ID_KEEPER: AtomicU32 = AtomicU32::new(1);

/// The ID of a symbol table local to an instance of [`SemanticAnalyser`].
#[derive(Clone)]
pub struct SymTableId(pub(super) u32);

impl SymTableId {
    pub fn into_index(self) -> usize {
        self.0 as usize
    }
}

/// Represents the ID of an identifier or function name uniquely among the compiler.
///
/// It's a simple wrapper around `u32` for giving it better semantic meaning.
pub struct SymbolId(u32);

impl SymbolId {
    /// Instantiates a new [`SymbolId`] in a thread-safe manner.
    pub fn new() -> Self {
        let id = SYMBOL_TABLES_ID_KEEPER.update(Ordering::SeqCst, Ordering::SeqCst, |old| old + 1);
        Self(id)
    }

    pub fn into_inner(self) -> u32 {
        self.0
    }

    pub fn get_inner(&self) -> u32 {
        self.0
    }
}

/// An entry of a symbol table.
pub enum SymbolEntry {
    Variable {
        id: SymbolId,
        name: String,
        d_type: DataType,
        initialized: bool,
        reachable: bool,
        /// The dimensions vector describes the length of each dimension of this variable:
        /// - a scalar variable would have a `dimensions = vec![1]`;
        /// - a n-tuple or a n-sized array would have a `dimensions = vec![n]`;
        /// - an o ⨉ n ⨉ m matrix would have a `dimensions = vec![o, n, m]`; and so on.
        dimensions: Vec<usize>,
        decl_span: Span,
        init_span: Span,
    },
    Function {
        id: SymbolId,
        name: String,
        symbol_table: SymTableId,
        reachable: bool,
        /// The (symbol) IDs of both functions and variables that this function directly
        /// calls/accesses.
        referenced_symbols: Vec<SymbolId>,
        return_type: DataType,
        def_span: Span,
    },
}

#[derive(Default)]
pub struct SymbolTable {
    parent_symbol_table: Option<Box<RefCell<SymbolTable>>>,
    table: HashMap<SymbolId, SymbolEntry>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }
}

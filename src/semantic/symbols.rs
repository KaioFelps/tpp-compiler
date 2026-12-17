use std::{
    collections::HashMap,
    sync::atomic::{AtomicU32, Ordering},
};

#[allow(unused)]
use crate::semantic::SemanticAnalyser;
use crate::semantic::ast::DataType;
use crate::span::Span;

// must start at 1 because this is the first ID to ever exist
static SYMBOL_TABLES_ID_KEEPER: AtomicU32 = AtomicU32::new(1);

/// The ID of a symbol table local to an instance of [`SemanticAnalyser`]
/// (an index into its `master_vec`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymTableId(pub(super) u32);

impl SymTableId {
    pub fn into_index(self) -> usize {
        self.0 as usize
    }
}

/// Represents the ID of an identifier or function name uniquely among the compiler.
///
/// It's a simple wrapper around `u32` for giving it better semantic meaning.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
#[derive(Debug)]
pub enum SymbolEntry {
    Variable {
        id: SymbolId,
        name: String,
        /// The type as declared in the source code
        ///
        /// ## Note
        /// Arrays are represented as [`DataType::ArrayOf`] instances.
        d_type: DataType,
        initialized: bool,
        reachable: bool,
        /// The dimensions vector describes the length of each dimension of this variable:
        /// - a scalar variable would have a `dimensions = vec![1]`;
        /// - a n-tuple or a n-sized array would have a `dimensions = vec![n]`;
        /// - an o ⨉ n ⨉ m matrix would have a `dimensions = vec![o, n, m]`; and so on.
        ///
        /// ## Note
        /// An array whose size isn't a literal has `0` in that dimension.
        dimensions: Vec<usize>,
        decl_span: Span,
        init_span: Span,
    },
    Function {
        id: SymbolId,
        name: String,
        /// The scope of this function (i.e., the symbols table where its parameters and
        /// top-level locals are stored).
        symbol_table: SymTableId,
        reachable: bool,
        /// The (symbol) IDs of both functions and variables that this function directly
        /// calls/accesses.
        referenced_symbols: Vec<SymbolId>,
        return_type: DataType,
        def_span: Span,
    },
}

impl SymbolEntry {
    pub fn id(&self) -> SymbolId {
        match self {
            Self::Variable { id, .. } | Self::Function { id, .. } => id.clone(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Variable { name, .. } | Self::Function { name, .. } => name,
        }
    }
}

#[derive(Default, Debug)]
pub struct SymbolTable {
    /// The enclosing scope (it's `None` when this is the global one).
    parent_symbol_table: Option<SymTableId>,
    table: HashMap<SymbolId, SymbolEntry>,
    /// A (name, id) map of the *first* symbol declared with that name in this table.
    /// This allows tracing of the redeclaration of variables.
    by_name: HashMap<String, SymbolId>,
}

impl SymbolTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn new_child_of(parent: SymTableId) -> Self {
        Self {
            parent_symbol_table: Some(parent),
            ..Self::default()
        }
    }

    pub fn parent(&self) -> Option<SymTableId> {
        self.parent_symbol_table
    }

    /// Inserts the entry.
    ///
    /// If its name was already declared in this very table, the entry is still stored
    /// (so that the AST's [`SymbolId`] keeps valid), but name lookups keep resolving
    /// to the first declaration.
    ///
    /// Detecting/reporting redeclarations is up to a later pass (that will use the
    /// first declarations table).
    pub fn insert(&mut self, entry: SymbolEntry) {
        self.by_name.entry(entry.name().to_owned()).or_insert(entry.id());
        self.table.insert(entry.id(), entry);
    }

    /// Looks the name up in this table only (not in the parents).
    pub fn lookup(&self, name: &str) -> Option<SymbolId> {
        self.by_name.get(name).cloned()
    }

    pub fn get(&self, id: SymbolId) -> Option<&SymbolEntry> {
        self.table.get(&id)
    }

    pub fn get_mut(&mut self, id: SymbolId) -> Option<&mut SymbolEntry> {
        self.table.get_mut(&id)
    }
}

use serde::{Deserialize, Serialize};

/// Metrics for a single function or method.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FunctionMetrics {
    /// Function name.
    pub name: String,
    /// File where this function is defined.
    pub file: String,
    /// Starting line number.
    pub line: usize,
    /// Cyclomatic complexity.
    pub cyclomatic_complexity: u32,
    /// Cognitive complexity.
    pub cognitive_complexity: u32,
    /// Total lines including blanks and comments.
    pub total_lines: usize,
    /// Lines of code (non-blank, non-comment).
    pub code_lines: usize,
    /// Comment lines.
    pub comment_lines: usize,
    /// Blank lines.
    pub blank_lines: usize,
    /// Number of parameters.
    pub param_count: usize,
    /// Whether the function is async.
    pub is_async: bool,
    /// Whether the function is generic.
    pub is_generic: bool,
    /// Whether the function is public.
    pub is_public: bool,
    /// Whether the function is a method (has self).
    pub is_method: bool,
    /// Return type string.
    pub return_type: String,
    /// Maximum nesting depth in the function body.
    pub max_nesting_depth: usize,
    /// Whether the function has doc comments.
    pub has_doc_comment: bool,
    /// Containing struct/impl block name (if a method).
    pub containing_type: String,
}

/// Metrics for a single struct, enum, or union.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StructMetrics {
    /// Type name.
    pub name: String,
    /// File where this type is defined.
    pub file: String,
    /// Starting line number.
    pub line: usize,
    /// Kind: struct, enum, or union.
    pub kind: String,
    /// Number of fields (struct/union) or variants (enum).
    pub field_count: usize,
    /// Field visibility breakdown.
    pub public_fields: usize,
    /// Number of generic type parameters.
    pub generic_params: usize,
    /// Derived traits.
    pub derives: Vec<String>,
    /// Number of impl blocks.
    pub impl_count: usize,
    /// Total methods across all impl blocks.
    pub method_count: usize,
    /// Whether the type is public.
    pub is_public: bool,
    /// Whether the type has doc comments.
    pub has_doc_comment: bool,
}

/// Metrics for a single trait definition.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TraitMetrics {
    /// Trait name.
    pub name: String,
    /// File where this trait is defined.
    pub file: String,
    /// Starting line number.
    pub line: usize,
    /// Required methods (no default body).
    pub required_methods: usize,
    /// Methods with default implementations.
    pub default_methods: usize,
    /// Supertrait bounds.
    pub supertraits: Vec<String>,
    /// Associated types.
    pub associated_types: Vec<String>,
    /// Associated constants.
    pub associated_consts: Vec<String>,
    /// Whether the trait is public.
    pub is_public: bool,
    /// Whether the trait has doc comments.
    pub has_doc_comment: bool,
    /// Generic type parameters.
    pub generic_params: usize,
}

/// Module dependency metrics for the whole crate.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModuleDepsMetrics {
    /// All import paths found.
    pub imports: Vec<String>,
    /// External crate names used.
    pub external_crates: Vec<String>,
    /// Internal module paths.
    pub internal_modules: Vec<String>,
    /// Number of potential circular dependency groups.
    pub circular_dep_count: usize,
    /// Average imports per file.
    pub avg_imports_per_file: f64,
    /// Maximum imports in a single file.
    pub max_imports_per_file: usize,
    /// Most imported module.
    pub most_imported: String,
    /// Coupling score (0.0 to 1.0).
    pub coupling_score: f64,
}

/// Documentation coverage metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DocumentationMetrics {
    /// Total public items found.
    pub total_public_items: usize,
    /// Public items with doc comments.
    pub documented_items: usize,
    /// Documentation coverage ratio (0.0 to 1.0).
    pub coverage_ratio: f64,
    /// Files with module-level `//!` doc comments.
    pub files_with_module_docs: usize,
    /// Total files analyzed.
    pub total_files: usize,
    /// Number of items with quality doc comments (>= 20 chars).
    pub quality_doc_count: usize,
    /// Average doc comment length.
    pub avg_doc_length: f64,
}

/// Naming convention metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct NamingMetrics {
    /// Functions violating snake_case.
    pub snake_case_violations: usize,
    /// Types violating CamelCase.
    pub camel_case_violations: usize,
    /// Constants violating SCREAMING_SNAKE_CASE.
    pub screaming_snake_violations: usize,
    /// Identifiers that are too short (< 3 chars, excluding standard names).
    pub too_short_names: usize,
    /// Identifiers that are very long (> 40 chars).
    pub too_long_names: usize,
    /// Total identifiers checked.
    pub total_checked: usize,
    /// Violation rate (0.0 to 1.0).
    pub violation_rate: f64,
}

/// Concurrency pattern metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConcurrencyMetrics {
    /// Number of async functions.
    pub async_fn_count: usize,
    /// Number of await expressions.
    pub await_count: usize,
    /// Number of Arc usages.
    pub arc_count: usize,
    /// Number of Mutex usages.
    pub mutex_count: usize,
    /// Number of RwLock usages.
    pub rwlock_count: usize,
    /// Number of Send bound usages.
    pub send_count: usize,
    /// Number of Sync bound usages.
    pub sync_count: usize,
    /// Number of channel usages (mpsc, etc.).
    pub channel_count: usize,
    /// Number of spawn calls (tokio::spawn, thread::spawn).
    pub spawn_count: usize,
    /// Files with any concurrency primitives.
    pub files_with_concurrency: usize,
}

/// Design pattern detection metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PatternMetrics {
    /// Builder pattern implementations found.
    pub builder_count: usize,
    /// Factory pattern implementations found.
    pub factory_count: usize,
    /// Newtype pattern implementations found.
    pub newtype_count: usize,
    /// Deref/DerefMut implementations found.
    pub deref_count: usize,
    /// From/Into implementations found.
    pub from_into_count: usize,
    /// Iterator implementations found.
    pub iterator_count: usize,
    /// Display/Debug implementations found.
    pub display_debug_count: usize,
    /// Error trait implementations found.
    pub error_impl_count: usize,
}

/// Code duplication metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DuplicationMetrics {
    /// Type 1 (exact) clone groups found.
    pub type1_clones: usize,
    /// Type 2 (renamed) clone groups found.
    pub type2_clones: usize,
    /// Type 3 (near-miss) clone groups found.
    pub type3_clones: usize,
    /// Total duplicated lines.
    pub duplicated_lines: usize,
    /// Duplication ratio (0.0 to 1.0).
    pub duplication_ratio: f64,
    /// Number of clone pairs.
    pub clone_pairs: Vec<ClonePair>,
}

/// A pair of duplicated code locations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClonePair {
    /// First file.
    pub file1: String,
    /// First location line.
    pub line1: usize,
    /// Second file.
    pub file2: String,
    /// Second location line.
    pub line2: usize,
    /// Number of similar lines.
    pub similar_lines: usize,
    /// Clone type: 1, 2, or 3.
    pub clone_type: u8,
}

/// Code organization metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct OrganizationMetrics {
    /// Files exceeding 500 lines.
    pub files_over_limit: usize,
    /// Files with more than 20 functions.
    pub files_with_many_functions: usize,
    /// Files with more than 10 types.
    pub files_with_many_types: usize,
    /// Maximum module nesting depth.
    pub max_module_depth: usize,
    /// Average file line count.
    pub avg_file_lines: f64,
    /// Average functions per file.
    pub avg_functions_per_file: f64,
}

/// Maintenance burden indicators.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BurdenMetrics {
    /// Number of magic number literals.
    pub magic_numbers: usize,
    /// Number of `#[allow(dead_code)]` attributes.
    pub dead_code_allows: usize,
    /// Number of `#[allow(unused_*)]` attributes.
    pub unused_allows: usize,
    /// Functions with more than 5 parameters.
    pub complex_signatures: usize,
    /// Functions with nesting depth > 4.
    pub deep_nesting_count: usize,
    /// TODO/FIXME/HACK comment count.
    pub todo_count: usize,
    /// `unwrap()` call count.
    pub unwrap_count: usize,
    /// `expect()` call count.
    pub expect_count: usize,
    /// `unsafe` block count.
    pub unsafe_count: usize,
    /// `panic!` / `unreachable!` / `unimplemented!` macro count.
    pub panic_count: usize,
    /// Clone call count.
    pub clone_count: usize,
}

/// Per-file metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FileMetrics {
    /// Relative file path.
    pub path: String,
    /// Total lines.
    pub total_lines: usize,
    /// Code lines.
    pub code_lines: usize,
    /// Comment lines.
    pub comment_lines: usize,
    /// Blank lines.
    pub blank_lines: usize,
    /// Number of functions defined.
    pub function_count: usize,
    /// Number of types (structs/enums/unions) defined.
    pub type_count: usize,
    /// Number of trait definitions.
    pub trait_count: usize,
    /// Number of use statements.
    pub use_count: usize,
    /// Whether the file has a module-level doc comment.
    pub has_module_doc: bool,
    /// Average complexity of functions in this file.
    pub avg_complexity: f64,
}

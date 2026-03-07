use syn::{visit::Visit, *};
use std::collections::HashMap;
use crate::metrics::ModuleDepsMetrics;

/// Visitor that collects module dependency metrics.
#[derive(Default, Clone)]
pub struct PackageVisitor {
    /// All import paths found.
    pub imports: Vec<String>,
    /// External crate names.
    pub external_crates: Vec<String>,
    /// Internal module paths.
    pub internal_modules: Vec<String>,
    /// Current file.
    pub file: String,
    /// Import count per file.
    pub file_import_counts: HashMap<String, usize>,
}

impl PackageVisitor {
    /// Create a new visitor for the given file.
    pub fn new(file: String) -> Self {
        Self { file, ..Default::default() }
    }
}

impl<'ast> Visit<'ast> for PackageVisitor {
    fn visit_item_use(&mut self, node: &'ast ItemUse) {
        let path = use_tree_to_string(&node.tree);
        self.imports.push(path.clone());
        *self.file_import_counts.entry(self.file.clone()).or_insert(0) += 1;

        // Determine if external or internal using the raw first path segment
        let first_segment = path.split("::").next().unwrap_or("");
        if first_segment == "crate" || first_segment == "super" || first_segment == "self" {
            self.internal_modules.push(path);
        } else {
            let crate_name = first_segment.to_string();
            if !crate_name.is_empty() && !self.external_crates.contains(&crate_name) {
                self.external_crates.push(crate_name);
            }
        }

        visit::visit_item_use(self, node);
    }

    fn visit_item_mod(&mut self, node: &'ast ItemMod) {
        self.internal_modules.push(node.ident.to_string());
        visit::visit_item_mod(self, node);
    }
}

/// Convert a use tree to a path string.
fn use_tree_to_string(tree: &UseTree) -> String {
    match tree {
        UseTree::Path(p) => format!("{}::{}", p.ident, use_tree_to_string(&p.tree)),
        UseTree::Name(n) => n.ident.to_string(),
        UseTree::Rename(r) => format!("{} as {}", r.ident, r.rename),
        UseTree::Glob(_) => "*".to_string(),
        UseTree::Group(g) => {
            let items: Vec<String> = g.items.iter().map(use_tree_to_string).collect();
            format!("{{{}}}", items.join(", "))
        }
    }
}

/// Aggregate per-file package data into a module deps summary.
pub fn aggregate_module_deps(visitors: &[PackageVisitor]) -> ModuleDepsMetrics {
    let mut all_imports: Vec<String> = Vec::new();
    let mut external_crates: Vec<String> = Vec::new();
    let mut internal_modules: Vec<String> = Vec::new();
    let mut import_count_map: HashMap<String, usize> = HashMap::new();
    let mut per_file_counts: Vec<usize> = Vec::new();

    for v in visitors {
        all_imports.extend(v.imports.iter().cloned());
        per_file_counts.push(v.imports.len());

        for ext in &v.external_crates {
            if !external_crates.contains(ext) {
                external_crates.push(ext.clone());
            }
        }
        for int in &v.internal_modules {
            if !internal_modules.contains(int) {
                internal_modules.push(int.clone());
            }
        }
        for imp in &v.imports {
            *import_count_map.entry(imp.clone()).or_insert(0) += 1;
        }
    }

    let most_imported = import_count_map.iter()
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k.clone())
        .unwrap_or_default();

    let total_imports = all_imports.len();
    let file_count = visitors.len();
    let avg_imports = if file_count > 0 {
        total_imports as f64 / file_count as f64
    } else {
        0.0
    };
    let max_imports = per_file_counts.iter().copied().max().unwrap_or(0);

    // Coupling score: average external imports per file
    let ext_count = visitors.iter()
        .map(|v| v.external_crates.len())
        .sum::<usize>();
    let coupling_score = if file_count > 0 {
        ((ext_count as f64 / file_count as f64) / 10.0).min(1.0)
    } else {
        0.0
    };

    ModuleDepsMetrics {
        imports: all_imports,
        external_crates,
        internal_modules,
        circular_dep_count: 0,
        avg_imports_per_file: avg_imports,
        max_imports_per_file: max_imports,
        most_imported,
        coupling_score,
    }
}

use syn::{visit::Visit, *};
use crate::metrics::PatternMetrics;

/// Visitor that detects design patterns.
#[derive(Default, Clone)]
pub struct PatternVisitor {
    /// Pattern detection results.
    pub metrics: PatternMetrics,
    /// Current file.
    pub file: String,
}

impl PatternVisitor {
    /// Create a new visitor for the given file.
    pub fn new(file: String) -> Self {
        Self { file, ..Default::default() }
    }
}

impl<'ast> Visit<'ast> for PatternVisitor {
    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let self_ty = &node.self_ty;
        let type_str = quote::quote!(#self_ty).to_string();

        for item in &node.items {
            if let ImplItem::Fn(method) = item {
                let name = method.sig.ident.to_string();
                // Builder pattern: type named *Builder or has build() method
                if name == "build" || type_str.contains("Builder") {
                    self.metrics.builder_count += 1;
                }
                // Factory pattern: fn new() or fn create() or fn from_*
                if name == "new" || name == "create" || name.starts_with("from_") {
                    self.metrics.factory_count += 1;
                }
            }
        }

        if let Some((_, trait_path, _)) = &node.trait_ {
            let trait_name = quote::quote!(#trait_path).to_string();
            detect_trait_patterns(&trait_name, &mut self.metrics);
        }

        // Newtype: single-field tuple struct with impl block
        visit::visit_item_impl(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        // Newtype pattern: tuple struct with one field
        if let Fields::Unnamed(f) = &node.fields {
            if f.unnamed.len() == 1 {
                self.metrics.newtype_count += 1;
            }
        }
        visit::visit_item_struct(self, node);
    }
}

/// Detect trait-based patterns from trait implementation name.
fn detect_trait_patterns(trait_name: &str, metrics: &mut PatternMetrics) {
    let clean = trait_name.split("::").last().unwrap_or(trait_name).trim();
    match clean {
        "Deref" | "DerefMut" => metrics.deref_count += 1,
        "From" | "Into" | "TryFrom" | "TryInto" => metrics.from_into_count += 1,
        "Iterator" | "IntoIterator" => metrics.iterator_count += 1,
        "Display" | "Debug" | "fmt :: Display" | "fmt :: Debug" => metrics.display_debug_count += 1,
        "Error" | "std :: error :: Error" => metrics.error_impl_count += 1,
        _ => {}
    }
}

/// Aggregate pattern metrics from multiple visitors.
pub fn aggregate_patterns(visitors: &[PatternVisitor]) -> PatternMetrics {
    let mut result = PatternMetrics::default();
    for v in visitors {
        result.builder_count += v.metrics.builder_count;
        result.factory_count += v.metrics.factory_count;
        result.newtype_count += v.metrics.newtype_count;
        result.deref_count += v.metrics.deref_count;
        result.from_into_count += v.metrics.from_into_count;
        result.iterator_count += v.metrics.iterator_count;
        result.display_debug_count += v.metrics.display_debug_count;
        result.error_impl_count += v.metrics.error_impl_count;
    }
    result
}

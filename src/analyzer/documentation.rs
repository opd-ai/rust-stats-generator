use syn::{visit::Visit, *};
use crate::metrics::DocumentationMetrics;
use crate::analyzer::function::has_doc_comment;

/// Visitor that collects documentation coverage metrics.
#[derive(Default, Clone)]
pub struct DocumentationVisitor {
    /// Documentation metrics accumulated.
    pub metrics: DocumentationMetrics,
}

impl<'ast> Visit<'ast> for DocumentationVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_type(&mut self, node: &'ast ItemType) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_type(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        if matches!(node.vis, Visibility::Public(_)) {
            self.metrics.total_public_items += 1;
            if has_doc_comment(&node.attrs) {
                self.metrics.documented_items += 1;
                update_doc_quality(&node.attrs, &mut self.metrics);
            }
        }
        visit::visit_item_const(self, node);
    }
}

/// Update quality metrics from doc attributes.
fn update_doc_quality(attrs: &[Attribute], metrics: &mut DocumentationMetrics) {
    for attr in attrs {
        if attr.path().is_ident("doc") {
            if let Meta::NameValue(nv) = &attr.meta {
                if let Expr::Lit(ExprLit { lit: Lit::Str(s), .. }) = &nv.value {
                    let text = s.value();
                    let len = text.trim().len();
                    if len >= 20 {
                        metrics.quality_doc_count += 1;
                    }
                    metrics.avg_doc_length += len as f64;
                }
            }
        }
    }
}

/// Aggregate documentation metrics from multiple visitors.
pub fn aggregate_documentation(
    visitors: &[DocumentationVisitor],
    sources: &[(String, String)],
) -> DocumentationMetrics {
    let mut result = DocumentationMetrics::default();

    for v in visitors {
        result.total_public_items += v.metrics.total_public_items;
        result.documented_items += v.metrics.documented_items;
        result.quality_doc_count += v.metrics.quality_doc_count;
        result.avg_doc_length += v.metrics.avg_doc_length;
    }

    result.total_files = sources.len();
    result.files_with_module_docs = sources.iter()
        .filter(|(_, src)| has_module_doc(src))
        .count();

    result.coverage_ratio = if result.total_public_items > 0 {
        result.documented_items as f64 / result.total_public_items as f64
    } else {
        1.0
    };

    if result.documented_items > 0 {
        result.avg_doc_length /= result.documented_items as f64;
    }

    result
}

/// Check if a source file has a module-level `//!` doc comment.
fn has_module_doc(source: &str) -> bool {
    source.lines().take(10).any(|l| {
        let t = l.trim();
        t.starts_with("//!") || t.starts_with("/*!")
    })
}

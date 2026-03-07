use syn::{visit::Visit, *};
use crate::metrics::TraitMetrics;
use crate::analyzer::function::has_doc_comment;

/// Visitor that collects trait metrics.
#[derive(Default)]
pub struct TraitVisitor {
    /// Collected trait metrics.
    pub traits: Vec<TraitMetrics>,
    /// Current file path.
    pub file: String,
}

impl TraitVisitor {
    /// Create a new visitor for the given file.
    pub fn new(file: String) -> Self {
        Self { file, ..Default::default() }
    }
}

impl<'ast> Visit<'ast> for TraitVisitor {
    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        let m = extract_trait_metrics(node, &self.file);
        self.traits.push(m);
        visit::visit_item_trait(self, node);
    }
}

/// Extract metrics from a trait item.
fn extract_trait_metrics(node: &ItemTrait, file: &str) -> TraitMetrics {
    let name = node.ident.to_string();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let has_doc = has_doc_comment(&node.attrs);
    let generic_params = node.generics.params.len();

    let supertraits = node.supertraits.iter()
        .map(|b| quote::quote!(#b).to_string())
        .collect();

    let mut required_methods = 0usize;
    let mut default_methods = 0usize;
    let mut associated_types = Vec::new();
    let mut associated_consts = Vec::new();

    for item in &node.items {
        match item {
            TraitItem::Fn(f) => {
                if f.default.is_some() {
                    default_methods += 1;
                } else {
                    required_methods += 1;
                }
            }
            TraitItem::Type(t) => {
                associated_types.push(t.ident.to_string());
            }
            TraitItem::Const(c) => {
                associated_consts.push(c.ident.to_string());
            }
            _ => {}
        }
    }

    TraitMetrics {
        name,
        file: file.to_string(),
        line: 0,
        required_methods,
        default_methods,
        supertraits,
        associated_types,
        associated_consts,
        is_public,
        has_doc_comment: has_doc,
        generic_params,
    }
}

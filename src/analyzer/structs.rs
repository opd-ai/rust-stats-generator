use syn::{visit::Visit, *};
use crate::metrics::StructMetrics;
use crate::analyzer::function::has_doc_comment;

/// Visitor that collects struct/enum/union metrics.
#[derive(Default)]
pub struct StructVisitor {
    /// Collected type metrics.
    pub structs: Vec<StructMetrics>,
    /// Current file path.
    pub file: String,
    /// Impl method counts keyed by type name.
    pub impl_methods: std::collections::HashMap<String, usize>,
    /// Impl counts keyed by type name.
    pub impl_counts: std::collections::HashMap<String, usize>,
}

impl StructVisitor {
    /// Create a new visitor for the given file.
    pub fn new(file: String) -> Self {
        Self { file, ..Default::default() }
    }
}

impl<'ast> Visit<'ast> for StructVisitor {
    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        let m = extract_struct_metrics(node, &self.file);
        self.structs.push(m);
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        let m = extract_enum_metrics(node, &self.file);
        self.structs.push(m);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_union(&mut self, node: &'ast ItemUnion) {
        let m = extract_union_metrics(node, &self.file);
        self.structs.push(m);
        visit::visit_item_union(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let type_name = super::function::type_to_string(&node.self_ty);
        let method_count = node.items.iter().filter(|i| matches!(i, ImplItem::Fn(_))).count();
        *self.impl_methods.entry(type_name.clone()).or_insert(0) += method_count;
        *self.impl_counts.entry(type_name).or_insert(0) += 1;
        visit::visit_item_impl(self, node);
    }
}

/// Extract metrics from a struct item.
fn extract_struct_metrics(node: &ItemStruct, file: &str) -> StructMetrics {
    let name = node.ident.to_string();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let has_doc = has_doc_comment(&node.attrs);
    let derives = collect_derives(&node.attrs);
    let generic_params = node.generics.params.len();

    let (field_count, public_fields) = match &node.fields {
        Fields::Named(f) => {
            let public = f.named.iter()
                .filter(|field| matches!(field.vis, Visibility::Public(_)))
                .count();
            (f.named.len(), public)
        }
        Fields::Unnamed(f) => {
            let public = f.unnamed.iter()
                .filter(|field| matches!(field.vis, Visibility::Public(_)))
                .count();
            (f.unnamed.len(), public)
        }
        Fields::Unit => (0, 0),
    };

    StructMetrics {
        name,
        file: file.to_string(),
        line: 0,
        kind: "struct".to_string(),
        field_count,
        public_fields,
        generic_params,
        derives,
        impl_count: 0,
        method_count: 0,
        is_public,
        has_doc_comment: has_doc,
    }
}

/// Extract metrics from an enum item.
fn extract_enum_metrics(node: &ItemEnum, file: &str) -> StructMetrics {
    let name = node.ident.to_string();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let has_doc = has_doc_comment(&node.attrs);
    let derives = collect_derives(&node.attrs);
    let generic_params = node.generics.params.len();
    let field_count = node.variants.len();

    StructMetrics {
        name,
        file: file.to_string(),
        line: 0,
        kind: "enum".to_string(),
        field_count,
        public_fields: 0,
        generic_params,
        derives,
        impl_count: 0,
        method_count: 0,
        is_public,
        has_doc_comment: has_doc,
    }
}

/// Extract metrics from a union item.
fn extract_union_metrics(node: &ItemUnion, file: &str) -> StructMetrics {
    let name = node.ident.to_string();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let has_doc = has_doc_comment(&node.attrs);
    let derives = collect_derives(&node.attrs);
    let generic_params = node.generics.params.len();
    let field_count = node.fields.named.len();

    StructMetrics {
        name,
        file: file.to_string(),
        line: 0,
        kind: "union".to_string(),
        field_count,
        public_fields: 0,
        generic_params,
        derives,
        impl_count: 0,
        method_count: 0,
        is_public,
        has_doc_comment: has_doc,
    }
}

/// Collect derive macro names from attributes.
pub fn collect_derives(attrs: &[Attribute]) -> Vec<String> {
    let mut derives = Vec::new();
    for attr in attrs {
        if attr.path().is_ident("derive") {
            if let Meta::List(list) = &attr.meta {
                let tokens = list.tokens.to_string();
                for item in tokens.split(',') {
                    let name = item.trim().to_string();
                    if !name.is_empty() {
                        derives.push(name);
                    }
                }
            }
        }
    }
    derives
}

/// Merge impl data into struct metrics.
pub fn merge_impl_data(
    structs: &mut Vec<StructMetrics>,
    impl_methods: &std::collections::HashMap<String, usize>,
    impl_counts: &std::collections::HashMap<String, usize>,
) {
    for s in structs.iter_mut() {
        if let Some(&mc) = impl_methods.get(&s.name) {
            s.method_count = mc;
        }
        if let Some(&ic) = impl_counts.get(&s.name) {
            s.impl_count = ic;
        }
    }
}

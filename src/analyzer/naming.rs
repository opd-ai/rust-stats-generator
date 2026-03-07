use syn::{visit::Visit, *};
use crate::metrics::NamingMetrics;

/// Visitor that checks naming conventions.
#[derive(Default, Clone)]
pub struct NamingVisitor {
    /// Naming violation counts.
    pub metrics: NamingMetrics,
}

/// Well-known short names that are acceptable (e.g., loop vars, type params).
const ALLOWED_SHORT: &[&str] = &[
    "i", "j", "k", "n", "x", "y", "z", "e", "f", "s", "t", "v", "r", "c",
    "ok", "id", "db", "fs", "io", "fn", "ty", "op", "rhs", "lhs",
];

impl<'ast> Visit<'ast> for NamingVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let name = node.sig.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_snake_case(&name) {
            self.metrics.snake_case_violations += 1;
        }
        check_length(&name, &mut self.metrics);
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        let name = node.sig.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_snake_case(&name) {
            self.metrics.snake_case_violations += 1;
        }
        check_length(&name, &mut self.metrics);
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        let name = node.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_camel_case(&name) {
            self.metrics.camel_case_violations += 1;
        }
        check_length(&name, &mut self.metrics);
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        let name = node.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_camel_case(&name) {
            self.metrics.camel_case_violations += 1;
        }
        check_length(&name, &mut self.metrics);
        visit::visit_item_enum(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        let name = node.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_camel_case(&name) {
            self.metrics.camel_case_violations += 1;
        }
        check_length(&name, &mut self.metrics);
        visit::visit_item_trait(self, node);
    }

    fn visit_item_const(&mut self, node: &'ast ItemConst) {
        let name = node.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_screaming_snake(&name) {
            self.metrics.screaming_snake_violations += 1;
        }
        visit::visit_item_const(self, node);
    }

    fn visit_item_static(&mut self, node: &'ast ItemStatic) {
        let name = node.ident.to_string();
        self.metrics.total_checked += 1;
        if !is_screaming_snake(&name) {
            self.metrics.screaming_snake_violations += 1;
        }
        visit::visit_item_static(self, node);
    }
}

/// Check if a name follows snake_case.
fn is_snake_case(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    // snake_case: all lowercase, digits, underscores; may start with _
    name.chars().all(|c| c.is_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Check if a name follows CamelCase (PascalCase).
fn is_camel_case(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    // Must start with uppercase
    let first = name.chars().next().unwrap_or('a');
    if !first.is_uppercase() {
        return false;
    }
    // No underscores (except leading/trailing)
    !name.trim_start_matches('_').trim_end_matches('_').contains('_')
}

/// Check if a name follows SCREAMING_SNAKE_CASE.
fn is_screaming_snake(name: &str) -> bool {
    if name.is_empty() {
        return true;
    }
    name.chars().all(|c| c.is_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Check identifier length and update metrics.
fn check_length(name: &str, metrics: &mut NamingMetrics) {
    let stripped = name.trim_start_matches('_');
    if stripped.len() < 3 && !ALLOWED_SHORT.contains(&stripped) {
        metrics.too_short_names += 1;
    }
    if name.len() > 40 {
        metrics.too_long_names += 1;
    }
}

/// Aggregate naming metrics from multiple visitors.
pub fn aggregate_naming(visitors: &[NamingVisitor]) -> NamingMetrics {
    let mut result = NamingMetrics::default();
    for v in visitors {
        result.snake_case_violations += v.metrics.snake_case_violations;
        result.camel_case_violations += v.metrics.camel_case_violations;
        result.screaming_snake_violations += v.metrics.screaming_snake_violations;
        result.too_short_names += v.metrics.too_short_names;
        result.too_long_names += v.metrics.too_long_names;
        result.total_checked += v.metrics.total_checked;
    }

    let total_violations = result.snake_case_violations
        + result.camel_case_violations
        + result.screaming_snake_violations;

    result.violation_rate = if result.total_checked > 0 {
        total_violations as f64 / result.total_checked as f64
    } else {
        0.0
    };

    result
}

use syn::{visit::Visit, *};
use crate::metrics::ConcurrencyMetrics;

/// Visitor that detects concurrency patterns.
#[derive(Default, Clone)]
pub struct ConcurrencyVisitor {
    /// Accumulated concurrency metrics.
    pub metrics: ConcurrencyMetrics,
    /// Whether this file has any concurrency usage.
    pub has_concurrency: bool,
}

impl<'ast> Visit<'ast> for ConcurrencyVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        if node.sig.asyncness.is_some() {
            self.metrics.async_fn_count += 1;
            self.has_concurrency = true;
        }
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        if node.sig.asyncness.is_some() {
            self.metrics.async_fn_count += 1;
            self.has_concurrency = true;
        }
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_expr_await(&mut self, node: &'ast ExprAwait) {
        self.metrics.await_count += 1;
        self.has_concurrency = true;
        visit::visit_expr_await(self, node);
    }

    fn visit_expr_call(&mut self, node: &'ast ExprCall) {
        if let Expr::Path(p) = &*node.func {
            let path_str = quote::quote!(#p).to_string();
            detect_call_patterns(&path_str, &mut self.metrics);
            if is_concurrency_call(&path_str) {
                self.has_concurrency = true;
            }
        }
        visit::visit_expr_call(self, node);
    }

    fn visit_type_path(&mut self, node: &'ast TypePath) {
        let type_str = quote::quote!(#node).to_string();
        detect_type_patterns(&type_str, &mut self.metrics);
        if is_concurrency_type(&type_str) {
            self.has_concurrency = true;
        }
        visit::visit_type_path(self, node);
    }
}

/// Detect patterns from a function call path.
fn detect_call_patterns(path: &str, metrics: &mut ConcurrencyMetrics) {
    if path.contains("spawn") {
        metrics.spawn_count += 1;
    }
    if path.contains("channel") || path.contains("mpsc") || path.contains("oneshot") {
        metrics.channel_count += 1;
    }
}

/// Detect patterns from a type path.
fn detect_type_patterns(type_str: &str, metrics: &mut ConcurrencyMetrics) {
    if type_str.contains("Arc") {
        metrics.arc_count += 1;
    }
    if type_str.contains("Mutex") {
        metrics.mutex_count += 1;
    }
    if type_str.contains("RwLock") {
        metrics.rwlock_count += 1;
    }
    if type_str.contains("Send") {
        metrics.send_count += 1;
    }
    if type_str.contains("Sync") {
        metrics.sync_count += 1;
    }
}

/// Check if a call path represents a concurrency primitive.
fn is_concurrency_call(path: &str) -> bool {
    path.contains("spawn") || path.contains("mpsc") || path.contains("channel")
}

/// Check if a type path represents a concurrency type.
fn is_concurrency_type(type_str: &str) -> bool {
    type_str.contains("Arc") || type_str.contains("Mutex") || type_str.contains("RwLock")
}

/// Aggregate concurrency metrics from multiple visitors.
pub fn aggregate_concurrency(visitors: &[ConcurrencyVisitor]) -> ConcurrencyMetrics {
    let mut result = ConcurrencyMetrics::default();
    for v in visitors {
        result.async_fn_count += v.metrics.async_fn_count;
        result.await_count += v.metrics.await_count;
        result.arc_count += v.metrics.arc_count;
        result.mutex_count += v.metrics.mutex_count;
        result.rwlock_count += v.metrics.rwlock_count;
        result.send_count += v.metrics.send_count;
        result.sync_count += v.metrics.sync_count;
        result.channel_count += v.metrics.channel_count;
        result.spawn_count += v.metrics.spawn_count;
        if v.has_concurrency {
            result.files_with_concurrency += 1;
        }
    }
    result
}

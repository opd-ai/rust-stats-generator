use syn::{visit::Visit, *};
use crate::metrics::{FunctionMetrics, FileMetrics};

/// Visitor that collects function metrics from a parsed AST.
#[derive(Default)]
pub struct FunctionVisitor {
    /// Collected function metrics.
    pub functions: Vec<FunctionMetrics>,
    /// Current file path.
    pub file: String,
    /// Current impl/type context.
    current_type: String,
}

impl FunctionVisitor {
    /// Create a new visitor for the given file.
    pub fn new(file: String) -> Self {
        Self { file, ..Default::default() }
    }
}

impl<'ast> Visit<'ast> for FunctionVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        let metrics = extract_fn_metrics(node, &self.file, &self.current_type);
        self.functions.push(metrics);
        visit::visit_item_fn(self, node);
    }

    fn visit_impl_item_fn(&mut self, node: &'ast ImplItemFn) {
        let metrics = extract_impl_fn_metrics(node, &self.file, &self.current_type);
        self.functions.push(metrics);
        visit::visit_impl_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        let prev = self.current_type.clone();
        if let Some((_, path, _)) = &node.trait_ {
            self.current_type = quote::quote!(#path).to_string();
        } else {
            self.current_type = type_to_string(&node.self_ty);
        }
        visit::visit_item_impl(self, node);
        self.current_type = prev;
    }

    fn visit_trait_item_fn(&mut self, node: &'ast TraitItemFn) {
        let metrics = extract_trait_fn_metrics(node, &self.file, &self.current_type);
        self.functions.push(metrics);
        visit::visit_trait_item_fn(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        let prev = self.current_type.clone();
        self.current_type = node.ident.to_string();
        visit::visit_item_trait(self, node);
        self.current_type = prev;
    }
}

/// Extract metrics from a free function item.
fn extract_fn_metrics(node: &ItemFn, file: &str, containing_type: &str) -> FunctionMetrics {
    let name = node.sig.ident.to_string();
    let is_async = node.sig.asyncness.is_some();
    let is_generic = !node.sig.generics.params.is_empty();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let param_count = count_params(&node.sig.inputs);
    let return_type = return_type_string(&node.sig.output);
    let has_doc = has_doc_comment(&node.attrs);
    let (cyclomatic, cognitive) = compute_complexity_for_block(&node.block);
    let (total, code, comment, blank) = count_block_lines(&node.block);
    let max_nesting = max_nesting_depth_block(&node.block);

    FunctionMetrics {
        name,
        file: file.to_string(),
        line: 0,
        cyclomatic_complexity: cyclomatic,
        cognitive_complexity: cognitive,
        total_lines: total,
        code_lines: code,
        comment_lines: comment,
        blank_lines: blank,
        param_count,
        is_async,
        is_generic,
        is_public,
        is_method: false,
        return_type,
        max_nesting_depth: max_nesting,
        has_doc_comment: has_doc,
        containing_type: containing_type.to_string(),
    }
}

/// Extract metrics from an impl method.
fn extract_impl_fn_metrics(node: &ImplItemFn, file: &str, containing_type: &str) -> FunctionMetrics {
    let name = node.sig.ident.to_string();
    let is_async = node.sig.asyncness.is_some();
    let is_generic = !node.sig.generics.params.is_empty();
    let is_public = matches!(node.vis, Visibility::Public(_));
    let is_method = node.sig.inputs.iter().any(|a| matches!(a, FnArg::Receiver(_)));
    let param_count = count_params(&node.sig.inputs);
    let return_type = return_type_string(&node.sig.output);
    let has_doc = has_doc_comment(&node.attrs);
    let (cyclomatic, cognitive) = compute_complexity_for_block(&node.block);
    let (total, code, comment, blank) = count_block_lines(&node.block);
    let max_nesting = max_nesting_depth_block(&node.block);

    FunctionMetrics {
        name,
        file: file.to_string(),
        line: 0,
        cyclomatic_complexity: cyclomatic,
        cognitive_complexity: cognitive,
        total_lines: total,
        code_lines: code,
        comment_lines: comment,
        blank_lines: blank,
        param_count,
        is_async,
        is_generic,
        is_public,
        is_method,
        return_type,
        max_nesting_depth: max_nesting,
        has_doc_comment: has_doc,
        containing_type: containing_type.to_string(),
    }
}

/// Extract metrics from a trait method.
fn extract_trait_fn_metrics(node: &TraitItemFn, file: &str, containing_type: &str) -> FunctionMetrics {
    let name = node.sig.ident.to_string();
    let is_async = node.sig.asyncness.is_some();
    let is_generic = !node.sig.generics.params.is_empty();
    let param_count = count_params(&node.sig.inputs);
    let return_type = return_type_string(&node.sig.output);
    let has_doc = has_doc_comment(&node.attrs);
    let (cyclomatic, cognitive) = if let Some(body) = &node.default {
        compute_complexity_for_block(body)
    } else {
        (1, 0)
    };
    let (total, code, comment, blank) = if let Some(body) = &node.default {
        count_block_lines(body)
    } else {
        (0, 0, 0, 0)
    };

    FunctionMetrics {
        name,
        file: file.to_string(),
        line: 0,
        cyclomatic_complexity: cyclomatic,
        cognitive_complexity: cognitive,
        total_lines: total,
        code_lines: code,
        comment_lines: comment,
        blank_lines: blank,
        param_count,
        is_async,
        is_generic,
        is_public: true,
        is_method: true,
        return_type,
        max_nesting_depth: 0,
        has_doc_comment: has_doc,
        containing_type: containing_type.to_string(),
    }
}

/// Count parameters in a function signature (excluding self).
fn count_params(inputs: &syn::punctuated::Punctuated<FnArg, syn::token::Comma>) -> usize {
    inputs.iter().filter(|a| matches!(a, FnArg::Typed(_))).count()
}

/// Convert a return type to a string.
fn return_type_string(output: &ReturnType) -> String {
    match output {
        ReturnType::Default => "()".to_string(),
        ReturnType::Type(_, ty) => quote::quote!(#ty).to_string(),
    }
}

/// Check if attributes contain a doc comment.
pub fn has_doc_comment(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|a| {
        a.path().is_ident("doc")
    })
}

/// Convert a type to its string representation.
pub fn type_to_string(ty: &Type) -> String {
    quote::quote!(#ty).to_string()
}

/// Compute cyclomatic and cognitive complexity for a block.
pub fn compute_complexity_for_block(block: &Block) -> (u32, u32) {
    let mut visitor = ComplexityCounter::default();
    visitor.visit_block(block);
    (1 + visitor.cyclomatic, visitor.cognitive)
}

/// Counter for complexity metrics.
#[derive(Default)]
struct ComplexityCounter {
    cyclomatic: u32,
    cognitive: u32,
    nesting: u32,
}

impl<'ast> Visit<'ast> for ComplexityCounter {
    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        self.cyclomatic += 1;
        self.cognitive += 1 + self.nesting;
        self.nesting += 1;
        // Count && and || in condition
        self.cyclomatic += count_bool_ops_in_expr(&node.cond);
        visit::visit_expr_if(self, node);
        self.nesting -= 1;
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.cyclomatic += 1;
        self.cognitive += 1 + self.nesting;
        self.nesting += 1;
        visit::visit_expr_while(self, node);
        self.nesting -= 1;
    }

    fn visit_expr_for_loop(&mut self, node: &'ast ExprForLoop) {
        self.cyclomatic += 1;
        self.cognitive += 1 + self.nesting;
        self.nesting += 1;
        visit::visit_expr_for_loop(self, node);
        self.nesting -= 1;
    }

    fn visit_expr_loop(&mut self, node: &'ast ExprLoop) {
        self.cyclomatic += 1;
        self.cognitive += 1 + self.nesting;
        self.nesting += 1;
        visit::visit_expr_loop(self, node);
        self.nesting -= 1;
    }

    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        let arms = node.arms.len();
        // Each arm adds to cyclomatic (minus 1 for the implicit default)
        self.cyclomatic += arms.saturating_sub(1) as u32;
        self.cognitive += 1 + self.nesting;
        self.nesting += 1;
        visit::visit_expr_match(self, node);
        self.nesting -= 1;
    }

    fn visit_arm(&mut self, node: &'ast Arm) {
        // Guard clauses add complexity
        if node.guard.is_some() {
            self.cyclomatic += 1;
            self.cognitive += 1;
        }
        visit::visit_arm(self, node);
    }

    fn visit_expr_try(&mut self, node: &'ast ExprTry) {
        // ? operator adds a branch
        self.cyclomatic += 1;
        visit::visit_expr_try(self, node);
    }

    fn visit_expr_closure(&mut self, node: &'ast ExprClosure) {
        self.nesting += 1;
        self.cognitive += self.nesting;
        visit::visit_expr_closure(self, node);
        self.nesting -= 1;
    }

    fn visit_expr_let(&mut self, node: &'ast ExprLet) {
        // if let / while let
        self.cyclomatic += 1;
        self.cognitive += 1;
        visit::visit_expr_let(self, node);
    }
}

/// Count boolean operators (&& and ||) in an expression for cyclomatic complexity.
fn count_bool_ops_in_expr(expr: &Expr) -> u32 {
    match expr {
        Expr::Binary(b) => {
            let is_bool = matches!(b.op, BinOp::And(_) | BinOp::Or(_));
            let base = if is_bool { 1 } else { 0 };
            base + count_bool_ops_in_expr(&b.left) + count_bool_ops_in_expr(&b.right)
        }
        _ => 0,
    }
}

/// Count lines in a block using span line information from the AST.
///
/// Returns `(total, code, comment, blank)`. When span data is not available
/// (synthetic or macro-generated code), all counts are zero.
///
/// Note: because the original source text is not accessible here, this function
/// reports all lines as code lines (comment_lines=0, blank_lines=0). For accurate
/// per-category counts, pass the source text via `count_file_lines` at the file level.
pub fn count_block_lines(block: &Block) -> (usize, usize, usize, usize) {
    let start_line = block.brace_token.span.open().start().line;
    let end_line = block.brace_token.span.close().end().line;

    if start_line == 0 || end_line < start_line {
        // Span data not available (e.g., synthetic or macro-generated code).
        return (0, 0, 0, 0);
    }

    let total = end_line - start_line + 1;
    // Without original source text, approximate: all lines reported as code.
    (total, total, 0, 0)
}

/// Compute maximum nesting depth in a block.
pub fn max_nesting_depth_block(block: &Block) -> usize {
    let mut visitor = NestingVisitor::default();
    visitor.visit_block(block);
    visitor.max_depth
}

/// Visitor to track maximum nesting depth.
#[derive(Default)]
struct NestingVisitor {
    max_depth: usize,
    current_depth: usize,
}

impl<'ast> Visit<'ast> for NestingVisitor {
    fn visit_expr_if(&mut self, node: &'ast ExprIf) {
        self.current_depth += 1;
        self.max_depth = self.max_depth.max(self.current_depth);
        visit::visit_expr_if(self, node);
        self.current_depth -= 1;
    }

    fn visit_expr_while(&mut self, node: &'ast ExprWhile) {
        self.current_depth += 1;
        self.max_depth = self.max_depth.max(self.current_depth);
        visit::visit_expr_while(self, node);
        self.current_depth -= 1;
    }

    fn visit_expr_for_loop(&mut self, node: &'ast ExprForLoop) {
        self.current_depth += 1;
        self.max_depth = self.max_depth.max(self.current_depth);
        visit::visit_expr_for_loop(self, node);
        self.current_depth -= 1;
    }

    fn visit_expr_loop(&mut self, node: &'ast ExprLoop) {
        self.current_depth += 1;
        self.max_depth = self.max_depth.max(self.current_depth);
        visit::visit_expr_loop(self, node);
        self.current_depth -= 1;
    }

    fn visit_expr_match(&mut self, node: &'ast ExprMatch) {
        self.current_depth += 1;
        self.max_depth = self.max_depth.max(self.current_depth);
        visit::visit_expr_match(self, node);
        self.current_depth -= 1;
    }

    fn visit_block(&mut self, node: &'ast Block) {
        visit::visit_block(self, node);
    }
}

/// Compute per-file line count metrics.
pub fn count_file_lines(source: &str) -> (usize, usize, usize, usize) {
    let total = source.lines().count();
    let code = source.lines().filter(|l| {
        let t = l.trim();
        !t.is_empty() && !t.starts_with("//")
    }).count();
    let comment = source.lines().filter(|l| l.trim().starts_with("//")).count();
    let blank = source.lines().filter(|l| l.trim().is_empty()).count();
    (total, code, comment, blank)
}

/// Build a FileMetrics for a parsed file.
pub fn build_file_metrics(
    path: &str,
    source: &str,
    functions: &[FunctionMetrics],
    file_metrics: &crate::metrics::FileMetrics,
) -> FileMetrics {
    let (total, code, comment, blank) = count_file_lines(source);
    let function_count = functions.iter().filter(|f| f.file == path).count();
    let avg_complexity = if function_count > 0 {
        functions.iter()
            .filter(|f| f.file == path)
            .map(|f| f.cyclomatic_complexity as f64)
            .sum::<f64>() / function_count as f64
    } else {
        0.0
    };

    FileMetrics {
        path: path.to_string(),
        total_lines: total,
        code_lines: code,
        comment_lines: comment,
        blank_lines: blank,
        function_count,
        type_count: file_metrics.type_count,
        trait_count: file_metrics.trait_count,
        use_count: file_metrics.use_count,
        has_module_doc: file_metrics.has_module_doc,
        avg_complexity,
    }
}

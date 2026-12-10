use crate::config::AppConfig;
use crate::postgres::SymbolRecord;
use anyhow::{Result, anyhow};
use serde_json::{Map, Value, json};
use std::sync::{Mutex, OnceLock};
use tree_sitter::{Language, Node, ParseOptions, ParseState, Parser};

#[derive(Debug, Clone)]
pub struct SyntaxChunk {
    pub chunk_index: i32,
    pub total_chunks: i32,
    pub start_line: i32,
    pub end_line: i32,
    pub start_byte: i32,
    pub end_byte: i32,
    pub metadata: Value,
}

#[derive(Debug, Clone)]
pub struct SyntaxAnalysis {
    pub structure: Value,
    pub imports: Value,
    pub exports: Value,
    pub call_references: Value,
    pub diagnostics: Value,
    pub symbols: Vec<SymbolRecord>,
    pub chunks: Vec<SyntaxChunk>,
    pub metrics: Value,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SyntaxPreflightShape {
    pub lexical_units: usize,
    pub identifier_runs: usize,
    pub punctuation_bytes: usize,
    pub line_count: usize,
    pub max_line_bytes: usize,
    pub max_delimiter_depth: usize,
    pub unmatched_closing_delimiters: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SyntaxPreflightContext {
    pub shape: SyntaxPreflightShape,
    pub parser_warm: bool,
    pub estimated_working_set_bytes: Option<u64>,
}

// Empirical admission profile from fresh-process Tree-sitter 0.25.10 runs on generated
// Rust/JSON/JavaScript/TypeScript/TSX/TOML corpora plus adversarial long-token, Unicode and
// whitespace-heavy source shapes. Floors include explicit headroom above observed peaks;
// these remain estimates, not a claimed hard upper bound. The parser progress callback
// remains active as a second line of defence if actual growth exceeds the estimate. See
// docs/INDEXER_AST_ADMISSION_CALIBRATION.md for fixtures, measurements and limitations.
const PROFILED_MAX_LEXICAL_UNITS: usize = 165_007;
const PROFILED_MAX_IDENTIFIER_RUNS: usize = 52_705;
const PROFILED_MAX_PUNCTUATION_BYTES: usize = 120_006;
const PROFILED_MAX_LINES: usize = 14_401;
const PROFILED_MAX_LINE_BYTES: usize = 363_643;
const PROFILED_MAX_DELIMITER_DEPTH: usize = 5;
const COLD_ADMISSION_FLOOR_BYTES: u64 = 105_000_000;
const COLD_BYTES_PER_LEXICAL_UNIT: u64 = 1_100;
const WARM_ADMISSION_FLOOR_BYTES: u64 = 4_194_304;
const WARM_BYTES_PER_LEXICAL_UNIT: u64 = 350;

pub(crate) fn estimate_tree_sitter_working_set_bytes(
    language: &str,
    shape: SyntaxPreflightShape,
    parser_warm: bool,
) -> Option<u64> {
    if !supports(language)
        || shape.lexical_units > PROFILED_MAX_LEXICAL_UNITS
        || shape.identifier_runs > PROFILED_MAX_IDENTIFIER_RUNS
        || shape.punctuation_bytes > PROFILED_MAX_PUNCTUATION_BYTES
        || shape.line_count > PROFILED_MAX_LINES
        || shape.max_line_bytes > PROFILED_MAX_LINE_BYTES
        || shape.max_delimiter_depth > PROFILED_MAX_DELIMITER_DEPTH
        || shape.unmatched_closing_delimiters > 0
    {
        return None;
    }

    let (profile_peak, bytes_per_unit) = if parser_warm {
        (WARM_ADMISSION_FLOOR_BYTES, WARM_BYTES_PER_LEXICAL_UNIT)
    } else {
        (COLD_ADMISSION_FLOOR_BYTES, COLD_BYTES_PER_LEXICAL_UNIT)
    };
    Some(profile_peak.max((shape.lexical_units as u64).saturating_mul(bytes_per_unit)))
}

// Allocation-free and deliberately conservative: punctuation in strings/comments is
// counted too. This is a source-shape signal for admission calibration, not a parser and
// never an asserted AST node count.
pub(crate) fn preflight_shape(content: &str) -> SyntaxPreflightShape {
    let mut shape = SyntaxPreflightShape {
        line_count: 1,
        ..SyntaxPreflightShape::default()
    };
    let mut in_identifier = false;
    let mut line_bytes = 0usize;
    let mut delimiter_depth = 0usize;

    for byte in content.bytes() {
        if byte == b'\n' {
            shape.max_line_bytes = shape.max_line_bytes.max(line_bytes);
            line_bytes = 0;
            shape.line_count = shape.line_count.saturating_add(1);
            in_identifier = false;
            continue;
        }
        line_bytes = line_bytes.saturating_add(1);

        if byte.is_ascii_whitespace() {
            in_identifier = false;
            continue;
        }

        let identifier_byte =
            byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$' || byte >= 0x80;
        if identifier_byte {
            if !in_identifier {
                shape.identifier_runs = shape.identifier_runs.saturating_add(1);
                shape.lexical_units = shape.lexical_units.saturating_add(1);
            }
            in_identifier = true;
            continue;
        }

        in_identifier = false;
        shape.punctuation_bytes = shape.punctuation_bytes.saturating_add(1);
        shape.lexical_units = shape.lexical_units.saturating_add(1);
        match byte {
            b'(' | b'[' | b'{' => {
                delimiter_depth = delimiter_depth.saturating_add(1);
                shape.max_delimiter_depth = shape.max_delimiter_depth.max(delimiter_depth);
            }
            b')' | b']' | b'}' => {
                if delimiter_depth == 0 {
                    shape.unmatched_closing_delimiters =
                        shape.unmatched_closing_delimiters.saturating_add(1);
                } else {
                    delimiter_depth = delimiter_depth.saturating_sub(1);
                }
            }
            _ => {}
        }
    }
    shape.max_line_bytes = shape.max_line_bytes.max(line_bytes);
    shape
}

pub fn supports(language: &str) -> bool {
    resolve_language(language).is_some()
}

// Amai indexes one source file at a time under its workload lock. Reusing one parser
// avoids repeatedly initializing and tearing down large grammar/parser state for every
// document, while keeping the cache to a single language so small hosts do not retain one
// parser per grammar. The returned Tree owns its parse nodes and remains valid after the
// parser mutex is released.
static SHARED_PARSER: OnceLock<Mutex<Option<(String, Parser)>>> = OnceLock::new();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SyntaxProgressPhase {
    Preflight,
    Parsing,
    AstProjection,
}

const AST_PROJECTION_CHECK_INTERVAL: usize = 128;

struct SyntaxProgressGuard<'a> {
    callback:
        Option<&'a mut dyn FnMut(SyntaxProgressPhase, Option<SyntaxPreflightContext>) -> bool>,
    work_since_check: usize,
    cancelled: bool,
}

impl<'a> SyntaxProgressGuard<'a> {
    fn new(
        callback: Option<
            &'a mut dyn FnMut(SyntaxProgressPhase, Option<SyntaxPreflightContext>) -> bool,
        >,
    ) -> Self {
        Self {
            callback,
            work_since_check: 0,
            cancelled: false,
        }
    }

    fn is_active(&self) -> bool {
        self.callback.is_some()
    }

    fn checkpoint(
        &mut self,
        phase: SyntaxProgressPhase,
        preflight: Option<SyntaxPreflightContext>,
        force: bool,
    ) -> bool {
        if self.cancelled {
            return true;
        }
        if !force {
            if self.callback.is_none() {
                return false;
            }
            self.work_since_check = self.work_since_check.saturating_add(1);
            if self.work_since_check < AST_PROJECTION_CHECK_INTERVAL {
                return false;
            }
        }
        self.work_since_check = 0;
        self.cancelled = self
            .callback
            .as_deref_mut()
            .is_some_and(|callback| callback(phase, preflight));
        self.cancelled
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SyntaxAdmissionCancelled {
    phase: &'static str,
}

impl std::fmt::Display for SyntaxAdmissionCancelled {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "tree-sitter analysis cancelled {}", self.phase)
    }
}

impl std::error::Error for SyntaxAdmissionCancelled {}

fn projection_guard_checkpoint(guard: &mut SyntaxProgressGuard<'_>) -> Result<()> {
    if guard.checkpoint(SyntaxProgressPhase::AstProjection, None, false) {
        Err(SyntaxAdmissionCancelled {
            phase: "during AST projection by memory admission guard",
        }
        .into())
    } else {
        Ok(())
    }
}

pub fn analyze(cfg: &AppConfig, language: &str, content: &str) -> Result<SyntaxAnalysis> {
    analyze_inner(cfg, language, content, None)
}

pub fn analyze_with_progress_guard(
    cfg: &AppConfig,
    language: &str,
    content: &str,
    should_cancel: &mut dyn FnMut(SyntaxProgressPhase, Option<SyntaxPreflightContext>) -> bool,
) -> Result<SyntaxAnalysis> {
    analyze_inner(cfg, language, content, Some(should_cancel))
}

fn analyze_inner(
    cfg: &AppConfig,
    language: &str,
    content: &str,
    should_cancel: Option<
        &mut dyn FnMut(SyntaxProgressPhase, Option<SyntaxPreflightContext>) -> bool,
    >,
) -> Result<SyntaxAnalysis> {
    let parser_language = resolve_language(language)
        .ok_or_else(|| anyhow!("unsupported tree-sitter language: {language}"))?;
    let mut progress_guard = SyntaxProgressGuard::new(should_cancel);
    let parser_cache = SHARED_PARSER.get_or_init(|| Mutex::new(None));
    let tree = {
        let mut cached = parser_cache
            .lock()
            .map_err(|_| anyhow!("shared tree-sitter parser cache lock poisoned"))?;
        let parser_warm = cached
            .as_ref()
            .is_some_and(|(cached_language, _)| cached_language == language);
        let preflight_shape = preflight_shape(content);
        let preflight_context = SyntaxPreflightContext {
            shape: preflight_shape,
            parser_warm,
            estimated_working_set_bytes: estimate_tree_sitter_working_set_bytes(
                language,
                preflight_shape,
                parser_warm,
            ),
        };
        if progress_guard.checkpoint(
            SyntaxProgressPhase::Preflight,
            Some(preflight_context),
            true,
        ) {
            return Err(SyntaxAdmissionCancelled {
                phase: "by memory admission guard during source-shape preflight",
            }
            .into());
        }
        if progress_guard.checkpoint(SyntaxProgressPhase::Parsing, None, true) {
            return Err(SyntaxAdmissionCancelled {
                phase: "before parser initialization by memory admission guard",
            }
            .into());
        }
        if cached
            .as_ref()
            .is_none_or(|(cached_language, _)| cached_language != language)
        {
            let mut parser = cached.take().map(|(_, parser)| parser).unwrap_or_default();
            parser
                .set_language(&parser_language)
                .map_err(|error| anyhow!("failed to load parser for {language}: {error}"))?;
            *cached = Some((language.to_string(), parser));
        }
        #[cfg(test)]
        profile_checkpoint("parser_ready");
        if progress_guard.checkpoint(SyntaxProgressPhase::Parsing, None, true) {
            return Err(SyntaxAdmissionCancelled {
                phase: "after parser initialization by memory admission guard",
            }
            .into());
        }
        let mut was_cancelled = false;
        let parsed_tree = if progress_guard.is_active() {
            let mut progress_callback = |_state: &ParseState| {
                let cancel = progress_guard.checkpoint(SyntaxProgressPhase::Parsing, None, true);
                was_cancelled |= cancel;
                cancel
            };
            let parse_options = ParseOptions::new().progress_callback(&mut progress_callback);
            let mut input = |byte_offset: usize, _position: tree_sitter::Point| {
                content.get(byte_offset..).unwrap_or("")
            };
            cached.as_mut().and_then(|(_, parser)| {
                parser.parse_with_options(&mut input, None, Some(parse_options))
            })
        } else {
            cached
                .as_mut()
                .and_then(|(_, parser)| parser.parse(content, None))
        };
        if was_cancelled {
            if let Some((_, parser)) = cached.as_mut() {
                // A cancelled parse must never publish a partial Tree even if a future
                // Tree-sitter version changes its cancellation return value. Reset the
                // parser so the next file does not resume the abandoned parse operation.
                parser.reset();
            }
            return Err(SyntaxAdmissionCancelled {
                phase: "during parsing by memory admission guard",
            }
            .into());
        }
        if let Some(tree) = parsed_tree {
            tree
        } else {
            if let Some((_, parser)) = cached.as_mut() {
                parser.reset();
            }
            return Err(anyhow!("tree-sitter returned no parse tree for {language}"));
        }
    };
    #[cfg(test)]
    profile_checkpoint("parse_tree_ready");
    if progress_guard.checkpoint(SyntaxProgressPhase::AstProjection, None, true) {
        return Err(SyntaxAdmissionCancelled {
            phase: "before AST projection by memory admission guard",
        }
        .into());
    }
    let root = tree.root_node();
    let bytes = content.as_bytes();

    let structure = json!(collect_structure(
        language,
        root,
        bytes,
        &mut progress_guard
    )?);
    #[cfg(test)]
    if std::env::var_os("AMAI_INDEXER_MEMORY_PROFILE_TRACE").is_some() {
        eprintln!(
            "SYNTAX_STRUCTURE_PROFILE language={language} rows={}",
            structure.as_array().map_or(0, Vec::len)
        );
    }
    #[cfg(test)]
    profile_checkpoint("structure_collected");
    let imports = json!(collect_nodes(
        language,
        root,
        bytes,
        import_kinds(language),
        &mut progress_guard
    )?);
    #[cfg(test)]
    profile_checkpoint("imports_collected");
    let exports = json!(collect_nodes(
        language,
        root,
        bytes,
        export_kinds(language),
        &mut progress_guard
    )?);
    #[cfg(test)]
    profile_checkpoint("exports_collected");
    let call_references = json!(collect_call_references(
        language,
        root,
        bytes,
        &mut progress_guard
    )?);
    #[cfg(test)]
    profile_checkpoint("calls_collected");
    let symbols = collect_symbols(language, root, bytes, &mut progress_guard)?;
    #[cfg(test)]
    profile_checkpoint("symbols_collected");
    let diagnostics = json!(collect_diagnostics(root, bytes, &mut progress_guard)?);
    #[cfg(test)]
    profile_checkpoint("diagnostics_collected");
    let metrics = collect_metrics(content, root, &mut progress_guard)?;
    #[cfg(test)]
    profile_checkpoint("metrics_collected");
    let chunks = collect_chunks(cfg, language, root, bytes, &symbols, &mut progress_guard)?;
    #[cfg(test)]
    profile_checkpoint("chunks_collected");

    Ok(SyntaxAnalysis {
        structure,
        imports,
        exports,
        call_references,
        diagnostics,
        symbols,
        chunks,
        metrics,
    })
}

#[cfg(test)]
fn profile_checkpoint(stage: &str) {
    if std::env::var_os("AMAI_INDEXER_MEMORY_PROFILE_TRACE").is_none() {
        return;
    }
    let Ok(status) = std::fs::read_to_string("/proc/self/status") else {
        return;
    };
    let mut rss_kib = None;
    let mut hwm_kib = None;
    for line in status.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let amount = value
            .split_whitespace()
            .next()
            .and_then(|v| v.parse::<u64>().ok());
        match key {
            "VmRSS" => rss_kib = amount,
            "VmHWM" => hwm_kib = amount,
            _ => {}
        }
    }
    eprintln!(
        "SYNTAX_MEMORY_PROFILE stage={stage} rss_bytes={:?} hwm_bytes={:?}",
        rss_kib.map(|value| value.saturating_mul(1024)),
        hwm_kib.map(|value| value.saturating_mul(1024)),
    );
}

fn resolve_language(language: &str) -> Option<Language> {
    match language {
        "rust" => Some(tree_sitter_rust::LANGUAGE.into()),
        "toml" => Some(tree_sitter_toml_ng::LANGUAGE.into()),
        "javascript" => Some(tree_sitter_javascript::LANGUAGE.into()),
        "typescript" => Some(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
        "tsx" => Some(tree_sitter_typescript::LANGUAGE_TSX.into()),
        "json" => Some(tree_sitter_json::LANGUAGE.into()),
        _ => None,
    }
}

fn collect_structure(
    language: &str,
    root: Node<'_>,
    bytes: &[u8],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<Value>> {
    let kinds = structure_kinds(language);
    let mut structure = Vec::new();
    for node in traverse(root) {
        projection_guard_checkpoint(progress_guard)?;
        if kinds.contains(&node.kind()) {
            structure.push(json!({
                "kind": node.kind(),
                "name": node_name(language, node, bytes),
                "start_line": (node.start_position().row + 1) as i32,
                "end_line": (node.end_position().row + 1) as i32,
                "start_byte": node.start_byte() as i32,
                "end_byte": node.end_byte() as i32
            }));
        }
    }
    Ok(structure)
}

fn collect_nodes(
    language: &str,
    root: Node<'_>,
    bytes: &[u8],
    kinds: &[&str],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    for node in traverse(root) {
        projection_guard_checkpoint(progress_guard)?;
        if kinds.contains(&node.kind()) {
            values.push(json!({
                "kind": node.kind(),
                "text": snippet(node, bytes, 240),
                "start_line": (node.start_position().row + 1) as i32,
                "end_line": (node.end_position().row + 1) as i32,
                "name": node_name(language, node, bytes)
            }));
        }
    }
    Ok(values)
}

fn collect_symbols(
    language: &str,
    root: Node<'_>,
    bytes: &[u8],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<SymbolRecord>> {
    let kinds = symbol_kinds(language);
    let mut symbols = Vec::new();
    for node in traverse(root) {
        projection_guard_checkpoint(progress_guard)?;
        if kinds.contains(&node.kind()) {
            if let Some(name) = node_name(language, node, bytes) {
                symbols.push(SymbolRecord {
                    name,
                    kind: node.kind().to_string(),
                    start_line: (node.start_position().row + 1) as i32,
                    end_line: (node.end_position().row + 1) as i32,
                    start_byte: node.start_byte() as i32,
                    end_byte: node.end_byte() as i32,
                    metadata: symbol_metadata(language, node, bytes),
                });
            }
        }
    }
    Ok(symbols)
}

fn symbol_metadata(language: &str, node: Node<'_>, bytes: &[u8]) -> Value {
    let mut metadata = Map::new();
    metadata.insert("language".to_string(), json!(language));
    metadata.insert("node_kind".to_string(), json!(node.kind()));
    if !(language == "json" && node.kind() == "pair") {
        metadata.insert("text".to_string(), json!(snippet(node, bytes, 240)));
    }
    if language == "rust"
        && let Some(owner) = rust_symbol_owner_context(node, bytes)
    {
        metadata.insert("owner_kind".to_string(), json!(owner.owner_kind));
        metadata.insert("owner_name".to_string(), json!(owner.owner_name));
        metadata.insert("owner_path".to_string(), json!(owner.owner_path));
        if let Some(trait_name) = owner.trait_name {
            metadata.insert("trait_name".to_string(), json!(trait_name));
        }
    }
    Value::Object(metadata)
}

#[derive(Debug, Clone)]
struct RustSymbolOwnerContext {
    owner_kind: String,
    owner_name: String,
    owner_path: String,
    trait_name: Option<String>,
}

fn rust_symbol_owner_context(node: Node<'_>, bytes: &[u8]) -> Option<RustSymbolOwnerContext> {
    let mut cursor = node.parent();
    while let Some(parent) = cursor {
        match parent.kind() {
            "impl_item" => {
                let owner_type = parent.child_by_field_name("type")?;
                let owner_name = rust_type_terminal_name(owner_type, bytes)?;
                let owner_path = rust_type_path(owner_type, bytes)?;
                let trait_name = parent
                    .child_by_field_name("trait")
                    .and_then(|trait_node| rust_type_path(trait_node, bytes));
                return Some(RustSymbolOwnerContext {
                    owner_kind: "impl_item".to_string(),
                    owner_name,
                    owner_path,
                    trait_name,
                });
            }
            "trait_item" => {
                let owner_name = node_name("rust", parent, bytes)?;
                return Some(RustSymbolOwnerContext {
                    owner_kind: "trait_item".to_string(),
                    owner_path: owner_name.clone(),
                    owner_name,
                    trait_name: None,
                });
            }
            _ => {
                cursor = parent.parent();
            }
        }
    }
    None
}

fn rust_type_path(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    match node.kind() {
        "generic_type" | "generic_type_with_turbofish" => node
            .child_by_field_name("type")
            .and_then(|inner| rust_type_path(inner, bytes)),
        "identifier" | "type_identifier" | "scoped_identifier" | "scoped_type_identifier" => {
            Some(trimmed_text(node, bytes))
        }
        _ => {
            let value = trimmed_text(node, bytes);
            (!value.is_empty()).then_some(value)
        }
    }
}

fn rust_type_terminal_name(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    match node.kind() {
        "generic_type" | "generic_type_with_turbofish" => node
            .child_by_field_name("type")
            .and_then(|inner| rust_type_terminal_name(inner, bytes)),
        "scoped_type_identifier" | "scoped_identifier" => node
            .child_by_field_name("name")
            .map(|name| trimmed_text(name, bytes)),
        "identifier" | "type_identifier" => Some(trimmed_text(node, bytes)),
        _ => rust_type_path(node, bytes).map(|path| {
            path.split("::")
                .filter(|segment| !segment.is_empty())
                .last()
                .unwrap_or(path.as_str())
                .to_string()
        }),
    }
}

fn collect_call_references(
    language: &str,
    root: Node<'_>,
    bytes: &[u8],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<Value>> {
    match language {
        "rust" => collect_rust_call_references(root, bytes, progress_guard),
        _ => Ok(Vec::new()),
    }
}

fn collect_rust_call_references(
    root: Node<'_>,
    bytes: &[u8],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<Value>> {
    let mut references = Vec::new();
    for node in traverse(root) {
        projection_guard_checkpoint(progress_guard)?;
        let reference = match node.kind() {
            "call_expression" => rust_call_reference(node, bytes),
            "macro_invocation" => rust_macro_reference(node, bytes),
            _ => None,
        };
        if let Some(reference) = reference {
            references.push(reference);
        }
    }
    Ok(references)
}

fn rust_call_reference(node: Node<'_>, bytes: &[u8]) -> Option<Value> {
    let function = node.child_by_field_name("function")?;
    let is_generic = function.kind() == "generic_function";
    let callee = if is_generic {
        function.child_by_field_name("function").unwrap_or(function)
    } else {
        function
    };
    let call_style = match callee.kind() {
        "identifier" => "identifier",
        "scoped_identifier" => "scoped_identifier",
        "field_expression" => "field_expression",
        _ => return None,
    };
    let callee_name = rust_callee_name(callee, bytes);
    let callee_path = Some(trimmed_text(callee, bytes));
    let receiver_text = if callee.kind() == "field_expression" {
        callee
            .child_by_field_name("value")
            .map(|value| snippet(value, bytes, 160))
    } else {
        None
    };
    let owner_context = rust_symbol_owner_context(node, bytes);
    Some(json!({
        "kind": node.kind(),
        "call_style": call_style,
        "callee_name": callee_name,
        "callee_path": callee_path,
        "receiver_text": receiver_text,
        "enclosing_owner_kind": owner_context.as_ref().map(|owner| owner.owner_kind.clone()),
        "enclosing_owner_name": owner_context.as_ref().map(|owner| owner.owner_name.clone()),
        "enclosing_owner_path": owner_context.as_ref().map(|owner| owner.owner_path.clone()),
        "enclosing_trait_name": owner_context.as_ref().and_then(|owner| owner.trait_name.clone()),
        "generic": is_generic,
        "start_line": (node.start_position().row + 1) as i32,
        "end_line": (node.end_position().row + 1) as i32,
        "text": snippet(node, bytes, 240),
    }))
}

fn rust_macro_reference(node: Node<'_>, bytes: &[u8]) -> Option<Value> {
    let macro_node = node.child_by_field_name("macro")?;
    let call_style = match macro_node.kind() {
        "identifier" => "macro_identifier",
        "scoped_identifier" => "macro_scoped_identifier",
        _ => return None,
    };
    let owner_context = rust_symbol_owner_context(node, bytes);
    Some(json!({
        "kind": node.kind(),
        "call_style": call_style,
        "callee_name": rust_callee_name(macro_node, bytes),
        "callee_path": trimmed_text(macro_node, bytes),
        "receiver_text": Value::Null,
        "enclosing_owner_kind": owner_context.as_ref().map(|owner| owner.owner_kind.clone()),
        "enclosing_owner_name": owner_context.as_ref().map(|owner| owner.owner_name.clone()),
        "enclosing_owner_path": owner_context.as_ref().map(|owner| owner.owner_path.clone()),
        "enclosing_trait_name": owner_context.as_ref().and_then(|owner| owner.trait_name.clone()),
        "generic": false,
        "start_line": (node.start_position().row + 1) as i32,
        "end_line": (node.end_position().row + 1) as i32,
        "text": snippet(node, bytes, 240),
    }))
}

fn rust_callee_name(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    match node.kind() {
        "identifier" => Some(trimmed_text(node, bytes)),
        "scoped_identifier" => node
            .child_by_field_name("name")
            .map(|name| trimmed_text(name, bytes)),
        "field_expression" => node
            .child_by_field_name("field")
            .map(|field| trimmed_text(field, bytes)),
        _ => None,
    }
}

fn collect_diagnostics(
    root: Node<'_>,
    bytes: &[u8],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<Value>> {
    let mut diagnostics = Vec::new();
    for node in traverse(root) {
        projection_guard_checkpoint(progress_guard)?;
        if node.is_error() || node.is_missing() {
            diagnostics.push(json!({
                "severity": "error",
                "kind": node.kind(),
                "start_line": (node.start_position().row + 1) as i32,
                "end_line": (node.end_position().row + 1) as i32,
                "start_byte": node.start_byte() as i32,
                "end_byte": node.end_byte() as i32,
                "text": snippet(node, bytes, 240)
            }));
        }
    }
    Ok(diagnostics)
}

fn collect_metrics(
    content: &str,
    root: Node<'_>,
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Value> {
    let mut total_lines = 0usize;
    let mut blank_lines = 0usize;
    for line in content.lines() {
        projection_guard_checkpoint(progress_guard)?;
        total_lines = total_lines.saturating_add(1);
        if line.trim().is_empty() {
            blank_lines = blank_lines.saturating_add(1);
        }
    }
    let mut node_count = 0usize;
    let mut error_count = 0usize;
    let mut max_depth = 0usize;
    for (node, depth) in traverse_with_depth(root) {
        projection_guard_checkpoint(progress_guard)?;
        node_count = node_count.saturating_add(1);
        if node.is_error() || node.is_missing() {
            error_count = error_count.saturating_add(1);
        }
        max_depth = max_depth.max(depth);
    }

    Ok(json!({
        "total_lines": total_lines,
        "code_lines": total_lines.saturating_sub(blank_lines),
        "comment_lines": 0,
        "blank_lines": blank_lines,
        "total_bytes": content.len(),
        "node_count": node_count,
        "error_count": error_count,
        "max_depth": max_depth
    }))
}

fn collect_chunks(
    cfg: &AppConfig,
    language: &str,
    root: Node<'_>,
    bytes: &[u8],
    symbols: &[SymbolRecord],
    progress_guard: &mut SyntaxProgressGuard<'_>,
) -> Result<Vec<SyntaxChunk>> {
    let mut nodes = Vec::new();
    let root_child_count = root.named_child_count();
    if root_child_count == 0 {
        nodes.push(root);
    } else {
        for child_index in 0..root_child_count {
            projection_guard_checkpoint(progress_guard)?;
            if let Some(child) = root.named_child(child_index) {
                append_chunk_nodes(child, cfg.chunk_max_bytes, progress_guard, &mut nodes)?;
            }
        }
    }
    // `collect_symbols()` uses the same pre-order source traversal, so symbol byte
    // offsets are already nondecreasing. Binary-search the existing slice instead of
    // allocating/sorting a second pointer array or scanning every symbol per chunk.
    let mut chunks = Vec::new();
    for node in nodes {
        projection_guard_checkpoint(progress_guard)?;
        if node.end_byte() <= node.start_byte() {
            continue;
        }
        let Ok(content) = node.utf8_text(bytes) else {
            continue;
        };
        if content.trim().is_empty() {
            continue;
        }
        let start_byte = node.start_byte() as i32;
        let end_byte = node.end_byte() as i32;
        let first_symbol = symbols.partition_point(|symbol| symbol.start_byte < start_byte);
        let end_symbol = symbols.partition_point(|symbol| symbol.start_byte < end_byte);
        let mut symbols_defined = Vec::new();
        for symbol in &symbols[first_symbol..end_symbol] {
            projection_guard_checkpoint(progress_guard)?;
            if symbol.end_byte <= end_byte {
                symbols_defined.push(symbol.name.clone());
            }
        }
        chunks.push(SyntaxChunk {
            chunk_index: 0,
            total_chunks: 0,
            start_line: (node.start_position().row + 1) as i32,
            end_line: (node.end_position().row + 1) as i32,
            start_byte,
            end_byte,
            metadata: json!({
                "language": language,
                "node_types": [node.kind()],
                "context_path": [],
                "symbols_defined": symbols_defined,
                "has_error_nodes": node.has_error()
            }),
        });
    }

    let total_chunks = chunks.len() as i32;
    for (index, chunk) in chunks.iter_mut().enumerate() {
        chunk.chunk_index = index as i32;
        chunk.total_chunks = total_chunks;
    }
    Ok(chunks)
}

fn append_chunk_nodes<'a>(
    root: Node<'a>,
    max_bytes: usize,
    progress_guard: &mut SyntaxProgressGuard<'_>,
    out: &mut Vec<Node<'a>>,
) -> Result<()> {
    // Iterative source-order DFS avoids recursion depth proportional to hostile or
    // generated syntax nesting and avoids materializing a temporary child Vec per node.
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        projection_guard_checkpoint(progress_guard)?;
        let child_count = node.named_child_count();
        let node_size = node.end_byte().saturating_sub(node.start_byte());
        if node_size <= max_bytes || child_count == 0 {
            out.push(node);
            continue;
        }
        let pending_before_children = pending.len();
        for child_index in (0..child_count).rev() {
            projection_guard_checkpoint(progress_guard)?;
            if let Some(child) = node.named_child(child_index) {
                pending.push(child);
            }
        }
        if pending.len() == pending_before_children {
            out.push(node);
        }
    }
    Ok(())
}

struct NodeTraversalFrame<'tree> {
    node: Node<'tree>,
    depth: usize,
    next_named_child: usize,
    yielded: bool,
}

struct NodeTraversal<'tree> {
    pending: Vec<NodeTraversalFrame<'tree>>,
}

impl<'tree> NodeTraversal<'tree> {
    fn new(root: Node<'tree>) -> Self {
        Self {
            pending: vec![NodeTraversalFrame {
                node: root,
                depth: 0,
                next_named_child: 0,
                yielded: false,
            }],
        }
    }
}

impl<'tree> Iterator for NodeTraversal<'tree> {
    type Item = (Node<'tree>, usize);

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let frame = self.pending.last_mut()?;
            if !frame.yielded {
                frame.yielded = true;
                return Some((frame.node, frame.depth));
            }

            let next_child = {
                let frame = self.pending.last_mut()?;
                let mut next_child = None;
                while frame.next_named_child < frame.node.named_child_count() {
                    let child_index = frame.next_named_child;
                    frame.next_named_child = frame.next_named_child.saturating_add(1);
                    if let Some(child) = frame.node.named_child(child_index) {
                        next_child = Some((child, frame.depth.saturating_add(1)));
                        break;
                    }
                }
                next_child
            };
            if let Some((child, depth)) = next_child {
                self.pending.push(NodeTraversalFrame {
                    node: child,
                    depth,
                    next_named_child: 0,
                    yielded: false,
                });
            } else {
                self.pending.pop();
            }
        }
    }
}

fn traverse(root: Node<'_>) -> impl Iterator<Item = Node<'_>> {
    NodeTraversal::new(root).map(|(node, _)| node)
}

fn traverse_with_depth(root: Node<'_>) -> NodeTraversal<'_> {
    NodeTraversal::new(root)
}

fn node_name(language: &str, node: Node<'_>, bytes: &[u8]) -> Option<String> {
    if let Some(name_node) = node.child_by_field_name("name") {
        return Some(trimmed_text(name_node, bytes));
    }

    match (language, node.kind()) {
        ("toml", "pair") | ("toml", "table") | ("toml", "array_table") => {
            let mut cursor = node.walk();
            node.named_children(&mut cursor)
                .next()
                .map(|child| trimmed_text(child, bytes))
        }
        ("json", "pair") => node
            .child_by_field_name("key")
            .map(|key| trimmed_text(key, bytes))
            .map(|raw_key| serde_json::from_str::<String>(&raw_key).unwrap_or(raw_key)),
        _ => None,
    }
}

fn snippet(node: Node<'_>, bytes: &[u8], max_chars: usize) -> String {
    let text = node.utf8_text(bytes).unwrap_or("").trim();
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        text.chars().take(max_chars).collect::<String>()
    }
}

fn trimmed_text(node: Node<'_>, bytes: &[u8]) -> String {
    node.utf8_text(bytes).unwrap_or("").trim().to_string()
}

fn structure_kinds(language: &str) -> &'static [&'static str] {
    match language {
        "rust" => &[
            "function_item",
            "struct_item",
            "enum_item",
            "trait_item",
            "impl_item",
            "mod_item",
            "const_item",
            "static_item",
            "type_item",
            "macro_definition",
        ],
        "toml" => &["table", "array_table", "pair"],
        "javascript" | "typescript" | "tsx" => &[
            "function_declaration",
            "class_declaration",
            "method_definition",
            "interface_declaration",
            "type_alias_declaration",
            "enum_declaration",
        ],
        // JSON key/value pairs are indexed as named symbols. Keep only their
        // object/array containers in the generic structure projection to avoid
        // duplicating every pair as an anonymous structure node.
        "json" => &["object", "array"],
        _ => &[],
    }
}

fn symbol_kinds(language: &str) -> &'static [&'static str] {
    match language {
        "rust" => &[
            "function_item",
            "struct_item",
            "enum_item",
            "trait_item",
            "impl_item",
            "mod_item",
            "const_item",
            "static_item",
            "type_item",
        ],
        "toml" => &["pair", "table", "array_table"],
        "javascript" | "typescript" | "tsx" => &[
            "function_declaration",
            "class_declaration",
            "method_definition",
            "interface_declaration",
            "type_alias_declaration",
            "enum_declaration",
            "lexical_declaration",
            "variable_declarator",
        ],
        "json" => &["pair"],
        _ => &[],
    }
}

fn import_kinds(language: &str) -> &'static [&'static str] {
    match language {
        "rust" => &["use_declaration"],
        "javascript" | "typescript" | "tsx" => &["import_statement"],
        _ => &[],
    }
}

fn export_kinds(language: &str) -> &'static [&'static str] {
    match language {
        "javascript" | "typescript" | "tsx" => &[
            "export_statement",
            "export_clause",
            "export_default_declaration",
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::{SyntaxProgressPhase, analyze};
    use crate::config::AppConfig;
    use serde_json::json;

    fn test_config() -> AppConfig {
        AppConfig {
            stack_name: "amai".to_string(),
            pg_db: "amai".to_string(),
            app_db_user: "amai".to_string(),
            app_db_password: "amai".to_string(),
            postgres_dsn: "postgres://localhost/unused".to_string(),
            app_postgres_dsn: "postgres://localhost/unused".to_string(),
            qdrant_url: "http://127.0.0.1:6334".to_string(),
            qdrant_http_url: "http://127.0.0.1:6334".to_string(),
            qdrant_collection_code: "test".to_string(),
            benchmark_qdrant_http_url: None,
            benchmark_qdrant_collection_code: None,
            qdrant_alias_code: "test".to_string(),
            qdrant_collection_memory: "memory".to_string(),
            qdrant_alias_memory: "memory".to_string(),
            qdrant_code_dim: 384,
            qdrant_memory_dim: 384,
            qdrant_distance: "Cosine".to_string(),
            s3_endpoint: "http://127.0.0.1:9000".to_string(),
            s3_region: "us-east-1".to_string(),
            s3_access_key: "test".to_string(),
            s3_secret_key: "test".to_string(),
            s3_bucket_artifacts: "artifacts".to_string(),
            s3_bucket_transcripts: "transcripts".to_string(),
            s3_bucket_context: "context".to_string(),
            nats_url: "nats://127.0.0.1:4222".to_string(),
            nats_http_url: "http://127.0.0.1:8222".to_string(),
            edge_cache_path: "/tmp/edge-cache-test.db".into(),
            default_retrieval_mode: "local_strict".to_string(),
            code_embed_model: "multilingual_e5_small".to_string(),
            memory_embed_model: "multilingual_e5_small".to_string(),
            chunk_max_bytes: 512,
            fallback_chunk_lines: 40,
            fallback_chunk_overlap_lines: 5,
            local_fast_cache_ttl_ms: 5_000,
        }
    }

    #[test]
    fn preflight_shape_counts_source_complexity_without_allocating_or_parsing() {
        let shape = super::preflight_shape("fn f(x) { return x + 1; }\n");
        assert_eq!(shape.identifier_runs, 6);
        assert_eq!(shape.punctuation_bytes, 6);
        assert_eq!(shape.lexical_units, 12);
        assert_eq!(shape.line_count, 2);
        assert_eq!(shape.max_line_bytes, 25);
        assert_eq!(shape.max_delimiter_depth, 1);
        assert_eq!(shape.unmatched_closing_delimiters, 0);

        let malformed = super::preflight_shape("}} alpha\n");
        assert_eq!(malformed.unmatched_closing_delimiters, 2);
        assert_eq!(malformed.lexical_units, 3);
    }

    #[test]
    fn preflight_estimate_is_language_scoped_and_distinguishes_cold_from_warm_parser() {
        let shape = super::preflight_shape("pub struct Sample { field: u64 }\n");
        let cold = super::estimate_tree_sitter_working_set_bytes("rust", shape, false)
            .expect("profiled Rust source shape");
        let warm = super::estimate_tree_sitter_working_set_bytes("rust", shape, true)
            .expect("warm profiled Rust source shape");
        assert!(cold > warm);
        assert_eq!(cold, super::COLD_ADMISSION_FLOOR_BYTES);
        assert_eq!(warm, super::WARM_ADMISSION_FLOOR_BYTES);
        assert!(super::estimate_tree_sitter_working_set_bytes("unknown", shape, false).is_none());

        let outside_profile = super::SyntaxPreflightShape {
            lexical_units: super::PROFILED_MAX_LEXICAL_UNITS + 1,
            ..shape
        };
        assert!(
            super::estimate_tree_sitter_working_set_bytes("rust", outside_profile, false).is_none()
        );

        let deeply_nested = super::SyntaxPreflightShape {
            max_delimiter_depth: super::PROFILED_MAX_DELIMITER_DEPTH + 1,
            ..shape
        };
        assert!(
            super::estimate_tree_sitter_working_set_bytes("rust", deeply_nested, false).is_none()
        );

        let malformed = super::SyntaxPreflightShape {
            unmatched_closing_delimiters: 1,
            ..shape
        };
        assert!(super::estimate_tree_sitter_working_set_bytes("rust", malformed, false).is_none());

        let dense_punctuation = ";".repeat(super::PROFILED_MAX_PUNCTUATION_BYTES + 1);
        let dense_shape = super::preflight_shape(&dense_punctuation);
        assert!(
            super::estimate_tree_sitter_working_set_bytes("rust", dense_shape, false).is_none()
        );

        let giant_identifier = "identifier".repeat(super::PROFILED_MAX_LINE_BYTES / 10 + 1);
        let giant_shape = super::preflight_shape(&giant_identifier);
        assert!(
            super::estimate_tree_sitter_working_set_bytes("rust", giant_shape, false).is_none()
        );

        let deep_nesting = format!("{}x{}", "(".repeat(6), ")".repeat(6));
        let deep_shape = super::preflight_shape(&deep_nesting);
        assert_eq!(deep_shape.max_delimiter_depth, 6);
        assert!(super::estimate_tree_sitter_working_set_bytes("rust", deep_shape, false).is_none());
    }

    #[test]
    fn json_pairs_are_named_symbols_and_not_duplicate_structure_nodes() {
        let cfg = test_config();
        let analysis = analyze(
            &cfg,
            "json",
            r#"{"name":"A","items":[{"id":1},{"display\u005fname":"B"}]}"#,
        )
        .expect("JSON syntax analysis");

        let symbol_names = analysis
            .symbols
            .iter()
            .map(|symbol| symbol.name.as_str())
            .collect::<std::collections::BTreeSet<_>>();
        assert!(symbol_names.contains("name"));
        assert!(symbol_names.contains("items"));
        assert!(symbol_names.contains("id"));
        assert!(symbol_names.contains("display_name"));
        assert!(
            analysis
                .symbols
                .windows(2)
                .all(|pair| { pair[0].start_byte <= pair[1].start_byte })
        );
        assert!(analysis.symbols.iter().all(|symbol| {
            symbol.kind == "pair"
                && symbol.metadata["language"] == json!("json")
                && symbol.metadata.get("text").is_none()
        }));
        let structure = analysis.structure.as_array().expect("JSON structure");
        assert!(!structure.is_empty());
        assert!(
            structure
                .iter()
                .all(|node| { node["kind"] == json!("object") || node["kind"] == json!("array") })
        );
        assert!(analysis.diagnostics.as_array().unwrap().is_empty());
        assert!(analysis.chunks.windows(2).all(|pair| {
            pair[0].start_byte <= pair[1].start_byte && pair[0].end_byte <= pair[1].start_byte
        }));
        for chunk in &analysis.chunks {
            let expected = analysis
                .symbols
                .iter()
                .filter(|symbol| {
                    symbol.start_byte >= chunk.start_byte
                        && symbol.start_byte < chunk.end_byte
                        && symbol.end_byte <= chunk.end_byte
                })
                .map(|symbol| symbol.name.as_str())
                .collect::<Vec<_>>();
            assert_eq!(chunk.metadata["symbols_defined"], json!(expected));
        }
    }

    #[test]
    fn progress_guard_can_cancel_parse_and_parser_recovers_for_the_next_file() {
        let cfg = test_config();
        let source = (0..20_000usize)
            .map(|index| format!("pub struct Generated{index};\n"))
            .collect::<String>();
        let mut guard_calls = 0usize;
        let result = super::analyze_with_progress_guard(&cfg, "rust", &source, &mut |phase, _| {
            if phase == SyntaxProgressPhase::Parsing {
                guard_calls = guard_calls.saturating_add(1);
                guard_calls >= 3
            } else {
                false
            }
        });
        let error = result.expect_err("the memory admission guard must cancel the AST parse");
        assert!(error.to_string().contains("cancelled during parsing"));
        assert!(
            error
                .downcast_ref::<super::SyntaxAdmissionCancelled>()
                .is_some(),
            "Resource Governor cancellation must remain a typed, retryable condition"
        );
        assert!(guard_calls >= 3, "progress callback was not exercised");

        let recovered = analyze(&cfg, "rust", "pub struct Recovered;")
            .expect("parser must recover after a cancelled parse");
        assert!(
            recovered
                .symbols
                .iter()
                .any(|symbol| symbol.name == "Recovered")
        );
    }

    #[test]
    fn progress_guard_can_reject_source_shape_before_parser_initialization() {
        let cfg = test_config();
        let mut observed_preflight = false;
        let result = super::analyze_with_progress_guard(
            &cfg,
            "rust",
            "pub struct PreflightRejected;",
            &mut |phase, context| {
                if phase == SyntaxProgressPhase::Preflight {
                    observed_preflight = true;
                    assert!(context.is_some_and(|value| {
                        value.estimated_working_set_bytes.is_some() && value.shape.lexical_units > 0
                    }));
                    true
                } else {
                    false
                }
            },
        );
        let error = result.expect_err("preflight denial must happen before parsing");
        assert!(
            error
                .to_string()
                .contains("memory admission guard during source-shape preflight")
        );
        assert!(
            error
                .downcast_ref::<super::SyntaxAdmissionCancelled>()
                .is_some(),
            "preflight denial must remain distinguishable from parser failure"
        );
        assert!(observed_preflight);
    }

    #[test]
    fn progress_guard_can_cancel_ast_projection_and_parser_recovers_for_the_next_file() {
        let cfg = test_config();
        let source = (0..2_000usize)
            .map(|index| format!("pub struct Projection{index};\n"))
            .collect::<String>();
        let mut projection_checks = 0usize;
        let result = super::analyze_with_progress_guard(&cfg, "rust", &source, &mut |phase, _| {
            if phase == SyntaxProgressPhase::AstProjection {
                projection_checks = projection_checks.saturating_add(1);
                projection_checks >= 2
            } else {
                false
            }
        });
        let error = result.expect_err("the memory admission guard must cancel AST projection");
        assert!(
            error
                .to_string()
                .contains("cancelled during AST projection")
        );
        assert!(
            error
                .downcast_ref::<super::SyntaxAdmissionCancelled>()
                .is_some(),
            "projection denial must remain distinguishable from parser failure"
        );
        assert_eq!(
            projection_checks, 2,
            "projection guard must be checked again while walking a large tree"
        );

        let recovered = analyze(&cfg, "rust", "pub struct ProjectionRecovered;")
            .expect("parser must recover after cancelled AST projection");
        assert!(
            recovered
                .symbols
                .iter()
                .any(|symbol| symbol.name == "ProjectionRecovered")
        );
    }

    #[test]
    fn shared_parser_switches_languages_without_cross_contamination() {
        let cfg = test_config();
        let rust_before = analyze(&cfg, "rust", "pub struct Before;").expect("Rust before");
        assert!(
            rust_before
                .symbols
                .iter()
                .any(|symbol| symbol.name == "Before")
        );

        let json = analyze(&cfg, "json", r#"{"field":1}"#).expect("JSON middle");
        assert!(json.symbols.iter().any(|symbol| symbol.name == "field"));

        let rust_after = analyze(&cfg, "rust", "pub struct After;").expect("Rust after");
        assert!(
            rust_after
                .symbols
                .iter()
                .any(|symbol| symbol.name == "After")
        );
        assert!(
            !rust_after
                .symbols
                .iter()
                .any(|symbol| symbol.name == "field")
        );
    }

    #[test]
    fn rust_analysis_collects_call_references() {
        let cfg = test_config();
        let analysis = analyze(
            &cfg,
            "rust",
            r#"
mod alpha;
use crate::alpha::beta_name;

pub fn runtime_summary() -> &'static str {
    println!("{}", beta_name());
    beta_name()
}
"#,
        )
        .expect("syntax analysis");
        let calls = analysis
            .call_references
            .as_array()
            .expect("call references");
        assert!(calls.iter().any(|call| {
            call["call_style"] == json!("identifier") && call["callee_name"] == json!("beta_name")
        }));
        assert!(calls.iter().any(|call| {
            call["call_style"] == json!("macro_identifier")
                && call["callee_name"] == json!("println")
        }));
    }

    #[test]
    fn rust_analysis_collects_impl_owner_metadata_for_methods() {
        let cfg = test_config();
        let analysis = analyze(
            &cfg,
            "rust",
            r#"
pub struct Beta;

impl Beta {
    pub fn new() -> Self {
        Self
    }
}
"#,
        )
        .expect("syntax analysis");
        let method = analysis
            .symbols
            .iter()
            .find(|symbol| symbol.name == "new")
            .expect("method symbol");
        assert_eq!(method.metadata["owner_kind"], json!("impl_item"));
        assert_eq!(method.metadata["owner_name"], json!("Beta"));
        assert_eq!(method.metadata["owner_path"], json!("Beta"));
    }

    #[test]
    fn rust_analysis_attaches_enclosing_owner_to_self_calls() {
        let cfg = test_config();
        let analysis = analyze(
            &cfg,
            "rust",
            r#"
pub struct Beta;

impl Beta {
    fn helper(&self) -> Self {
        Self
    }

    pub fn make(&self) -> Self {
        self.helper()
    }
}
"#,
        )
        .expect("syntax analysis");
        let call = analysis
            .call_references
            .as_array()
            .and_then(|calls| {
                calls
                    .iter()
                    .find(|call| call["call_style"] == json!("field_expression"))
            })
            .expect("self call");
        assert_eq!(call["receiver_text"], json!("self"));
        assert_eq!(call["enclosing_owner_kind"], json!("impl_item"));
        assert_eq!(call["enclosing_owner_name"], json!("Beta"));
        assert_eq!(call["enclosing_owner_path"], json!("Beta"));
    }

    #[test]
    fn rust_analysis_collects_trait_qualified_call_path() {
        let cfg = test_config();
        let analysis = analyze(
            &cfg,
            "rust",
            r#"
pub struct Beta;
pub trait Factory {
    fn make() -> Beta;
}

impl Factory for Beta {
    fn make() -> Beta {
        Beta
    }
}

pub fn runtime_summary() -> Beta {
    <Beta as Factory>::make()
}
"#,
        )
        .expect("syntax analysis");
        let call = analysis
            .call_references
            .as_array()
            .and_then(|calls| {
                calls.iter().find(|call| {
                    call["call_style"] == json!("scoped_identifier")
                        && call["callee_name"] == json!("make")
                })
            })
            .expect("trait qualified call");
        assert_eq!(call["callee_path"], json!("<Beta as Factory>::make"));
    }
}

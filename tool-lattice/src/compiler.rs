//! Iteration 5a: Deterministic Compact Schema Compiler (TSCG-inspired) &
//! Argument Canonicalizer (`ToolSandbox` + Anthropic *poka-yoke*).
//!
//! Compiles verbose JSON Schemas into an ultra-compact, unambiguous signature
//! grammar that cuts schema tokens by ~55%-70% while embedding concrete
//! `input_examples`, negative routing boundaries (`[NOT: ...]`), and logical
//! preconditions (`[PRE: ...]`) — leveling the playing field between 3B SLMs
//! and frontier LLMs.

use std::collections::BTreeMap;

use crate::error::{LatticeError, Result};
use crate::types::{estimate_tokens, JsonValue, ParamSpec, ParamType, ToolDescriptor};

#[derive(Debug, Clone, Copy)]
pub struct CompileOptions {
    pub include_example: bool,
    pub include_anti_patterns: bool,
    pub include_preconditions: bool,
    pub max_desc_chars: usize,
}

impl Default for CompileOptions {
    fn default() -> Self {
        Self {
            include_example: true,
            include_anti_patterns: true,
            include_preconditions: true,
            max_desc_chars: 96,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompiledTool {
    pub tool_id: String,
    pub compact_wire: String,
    pub compact_tokens: usize,
    pub verbose_json_tokens: usize,
    pub compression_ratio: f64,
}

/// Compiles a single `ToolDescriptor` into deterministic TSCG compact wire format.
pub fn compile_tool(tool: &ToolDescriptor, opts: CompileOptions) -> CompiledTool {
    let params_sig: Vec<String> = tool.params.iter().map(ParamSpec::compact_sig).collect();
    let mut out = format!(
        "{}({})->{}",
        tool.id,
        params_sig.join(","),
        tool.return_type
    );

    // Compact summary comment (single line, bounded length).
    let desc = truncate_inline(&tool.description, opts.max_desc_chars);
    out.push_str(" # ");
    out.push_str(&desc);

    if opts.include_preconditions && !tool.preconditions.is_empty() {
        out.push_str(" [PRE:");
        out.push_str(&tool.preconditions.join(","));
        out.push(']');
    }

    if opts.include_anti_patterns && !tool.anti_patterns.is_empty() {
        let anti = truncate_inline(&tool.anti_patterns.join("; "), 64);
        out.push_str(" [NOT:");
        out.push_str(&anti);
        out.push(']');
    }

    if opts.include_example {
        if let Some(ex) = tool.input_examples.first() {
            out.push_str(" ex:");
            out.push_str(&JsonValue::Object(ex.clone()).to_canonical_json());
        }
    }

    let compact_tokens = estimate_tokens(&out);
    let verbose_json_tokens = tool.verbose_json_tokens();
    let compression_ratio = if verbose_json_tokens > 0 {
        1.0 - (compact_tokens as f64 / verbose_json_tokens as f64)
    } else {
        0.0
    };

    CompiledTool {
        tool_id: tool.id.clone(),
        compact_wire: out,
        compact_tokens,
        verbose_json_tokens,
        compression_ratio,
    }
}

/// Compiles a full working set plus optional topological prerequisite hints into
/// one prompt-ready block.
pub fn render_working_set_block(
    tools: &[&ToolDescriptor],
    execution_chains: &[Vec<String>],
    opts: CompileOptions,
) -> (String, usize, usize) {
    let mut lines = Vec::with_capacity(tools.len() + execution_chains.len() + 2);
    let mut compact_tok = 0usize;
    let mut verbose_tok = 0usize;

    lines.push("TOOLS (compact grammar; call by exact id):".to_string());
    for tool in tools {
        let compiled = compile_tool(tool, opts);
        compact_tok += compiled.compact_tokens;
        verbose_tok += compiled.verbose_json_tokens;
        lines.push(compiled.compact_wire);
    }

    if !execution_chains.is_empty() {
        lines.push("PREREQUISITE ORDER:".to_string());
        for chain in execution_chains {
            let hint = format!("  {}", chain.join(" -> "));
            compact_tok += estimate_tokens(&hint);
            lines.push(hint);
        }
    }

    (lines.join("\n"), compact_tok, verbose_tok)
}

/// Result of canonicalizing & validating raw LLM/SLM-emitted tool arguments.
#[derive(Debug, Clone)]
pub struct CanonicalizedArgs {
    pub args: BTreeMap<String, JsonValue>,
    pub coercions_applied: Vec<String>,
}

/// Validates and deterministically canonicalizes tool arguments before execution.
///
/// Auto-recovers common SLM/LLM formatting glitches (stringified bools/ints,
/// case-mismatched enums, whitespace padding, relative paths when absolute is
/// required) while strictly rejecting path traversal, out-of-range values, and
/// missing required params with actionable self-correction hints.
pub fn canonicalize_and_validate(
    tool: &ToolDescriptor,
    raw_args: &BTreeMap<String, JsonValue>,
    workspace_root: &str,
) -> Result<CanonicalizedArgs> {
    let mut out = BTreeMap::new();
    let mut coercions = Vec::new();

    for spec in &tool.params {
        match raw_args.get(&spec.name) {
            None => {
                if spec.required {
                    return Err(LatticeError::ValidationFailed {
                        tool_id: tool.id.clone(),
                        parameter: spec.name.clone(),
                        message: "missing required parameter".to_string(),
                        hint: format!(
                            "provide '{}' of type {} ({})",
                            spec.name,
                            spec.param_type.compact_sig(),
                            spec.description
                        ),
                    });
                } else if let Some(def) = &spec.default_repr {
                    if let Some(parsed) = parse_default_literal(def, &spec.param_type) {
                        out.insert(spec.name.clone(), parsed);
                        coercions.push(format!("{}=default({def})", spec.name));
                    }
                }
            }
            Some(val) => {
                let canon = canonicalize_value(
                    &tool.id,
                    &spec.name,
                    val,
                    &spec.param_type,
                    workspace_root,
                    &mut coercions,
                )?;
                out.insert(spec.name.clone(), canon);
            }
        }
    }

    Ok(CanonicalizedArgs {
        args: out,
        coercions_applied: coercions,
    })
}

fn canonicalize_value(
    tool_id: &str,
    param_name: &str,
    val: &JsonValue,
    expected: &ParamType,
    workspace_root: &str,
    coercions: &mut Vec<String>,
) -> Result<JsonValue> {
    match expected {
        ParamType::Str => match val {
            JsonValue::Str(s) => {
                let trimmed = s.trim();
                if trimmed != s {
                    coercions.push(format!("{param_name}:trimmed"));
                }
                Ok(JsonValue::Str(trimmed.to_string()))
            }
            JsonValue::Int(n) => {
                coercions.push(format!("{param_name}:int->str"));
                Ok(JsonValue::Str(n.to_string()))
            }
            JsonValue::Bool(b) => {
                coercions.push(format!("{param_name}:bool->str"));
                Ok(JsonValue::Str(b.to_string()))
            }
            _ => Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected string".to_string(),
                hint: "pass a UTF-8 string value".to_string(),
            }),
        },
        ParamType::Bool => match val {
            JsonValue::Bool(b) => Ok(JsonValue::Bool(*b)),
            JsonValue::Str(s) => match s.trim().to_ascii_lowercase().as_str() {
                "true" | "1" | "yes" => {
                    coercions.push(format!("{param_name}:str->bool(true)"));
                    Ok(JsonValue::Bool(true))
                }
                "false" | "0" | "no" => {
                    coercions.push(format!("{param_name}:str->bool(false)"));
                    Ok(JsonValue::Bool(false))
                }
                _ => Err(LatticeError::ValidationFailed {
                    tool_id: tool_id.to_string(),
                    parameter: param_name.to_string(),
                    message: format!("cannot parse '{s}' as boolean"),
                    hint: "use boolean true or false".to_string(),
                }),
            },
            JsonValue::Int(0) => {
                coercions.push(format!("{param_name}:int->bool(false)"));
                Ok(JsonValue::Bool(false))
            }
            JsonValue::Int(1) => {
                coercions.push(format!("{param_name}:int->bool(true)"));
                Ok(JsonValue::Bool(true))
            }
            _ => Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected boolean".to_string(),
                hint: "use boolean true or false".to_string(),
            }),
        },
        ParamType::Int { min, max } => {
            let parsed = match val {
                JsonValue::Int(n) => *n,
                JsonValue::Str(s) => {
                    let trimmed = s.trim();
                    let n = trimmed
                        .parse::<i64>()
                        .map_err(|_| LatticeError::ValidationFailed {
                            tool_id: tool_id.to_string(),
                            parameter: param_name.to_string(),
                            message: format!("cannot parse '{trimmed}' as integer"),
                            hint: format!("provide integer matching {}", expected.compact_sig()),
                        })?;
                    coercions.push(format!("{param_name}:str->int"));
                    n
                }
                _ => {
                    return Err(LatticeError::ValidationFailed {
                        tool_id: tool_id.to_string(),
                        parameter: param_name.to_string(),
                        message: "expected integer".to_string(),
                        hint: format!("provide integer matching {}", expected.compact_sig()),
                    })
                }
            };
            if let Some(lo) = min {
                if parsed < *lo {
                    return Err(LatticeError::ValidationFailed {
                        tool_id: tool_id.to_string(),
                        parameter: param_name.to_string(),
                        message: format!("value {parsed} below minimum {lo}"),
                        hint: format!("provide integer >= {lo}"),
                    });
                }
            }
            if let Some(hi) = max {
                if parsed > *hi {
                    return Err(LatticeError::ValidationFailed {
                        tool_id: tool_id.to_string(),
                        parameter: param_name.to_string(),
                        message: format!("value {parsed} above maximum {hi}"),
                        hint: format!("provide integer <= {hi}"),
                    });
                }
            }
            Ok(JsonValue::Int(parsed))
        }
        ParamType::Float => match val {
            JsonValue::Float(x) if x.is_finite() => Ok(JsonValue::Float(*x)),
            JsonValue::Int(n) => {
                coercions.push(format!("{param_name}:int->f64"));
                Ok(JsonValue::Float(*n as f64))
            }
            JsonValue::Str(s) => {
                let x = s
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite())
                    .ok_or_else(|| LatticeError::ValidationFailed {
                        tool_id: tool_id.to_string(),
                        parameter: param_name.to_string(),
                        message: format!("cannot parse '{s}' as float"),
                        hint: "provide a finite decimal number".to_string(),
                    })?;
                coercions.push(format!("{param_name}:str->f64"));
                Ok(JsonValue::Float(x))
            }
            _ => Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected number".to_string(),
                hint: "provide a finite number".to_string(),
            }),
        },
        ParamType::Enum(allowed) => {
            let raw = val.as_str().ok_or_else(|| LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected enum string".to_string(),
                hint: format!("allowed values: [{}]", allowed.join(", ")),
            })?;
            let trimmed = raw.trim();
            if allowed.iter().any(|a| a == trimmed) {
                return Ok(JsonValue::Str(trimmed.to_string()));
            }
            if let Some(matched) = allowed
                .iter()
                .find(|a| a.eq_ignore_ascii_case(trimmed))
            {
                coercions.push(format!("{param_name}:case->{matched}"));
                return Ok(JsonValue::Str(matched.clone()));
            }
            Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: format!("invalid enum value '{trimmed}'"),
                hint: format!("choose one of: [{}]", allowed.join(", ")),
            })
        }
        ParamType::Path { absolute_only } => {
            let raw = val.as_str().ok_or_else(|| LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected path string".to_string(),
                hint: "pass a file path string".to_string(),
            })?;
            let trimmed = raw.trim();
            if trimmed.split('/').any(|seg| seg == "..") {
                return Err(LatticeError::ValidationFailed {
                    tool_id: tool_id.to_string(),
                    parameter: param_name.to_string(),
                    message: "path traversal ('..') is forbidden".to_string(),
                    hint: format!("use a normalized path inside '{workspace_root}'"),
                });
            }
            if *absolute_only && !trimmed.starts_with('/') {
                let root = workspace_root.trim_end_matches('/');
                let clean_rel = trimmed.trim_start_matches("./");
                let resolved = format!("{root}/{clean_rel}");
                coercions.push(format!("{param_name}:rel->abs({resolved})"));
                return Ok(JsonValue::Str(resolved));
            }
            Ok(JsonValue::Str(trimmed.to_string()))
        }
        ParamType::Array(inner) => match val {
            JsonValue::Array(items) => {
                let mut out = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    let sub_name = format!("{param_name}[{i}]");
                    out.push(canonicalize_value(
                        tool_id,
                        &sub_name,
                        item,
                        inner,
                        workspace_root,
                        coercions,
                    )?);
                }
                Ok(JsonValue::Array(out))
            }
            _ => Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected array".to_string(),
                hint: format!("provide an array of {}", inner.compact_sig()),
            }),
        },
        ParamType::Object(_) => match val {
            JsonValue::Object(m) => Ok(JsonValue::Object(m.clone())),
            _ => Err(LatticeError::ValidationFailed {
                tool_id: tool_id.to_string(),
                parameter: param_name.to_string(),
                message: "expected object".to_string(),
                hint: "provide a JSON object".to_string(),
            }),
        },
    }
}

fn parse_default_literal(def: &str, ty: &ParamType) -> Option<JsonValue> {
    let trimmed = def.trim().trim_matches('"');
    match ty {
        ParamType::Bool => match trimmed {
            "true" => Some(JsonValue::Bool(true)),
            "false" => Some(JsonValue::Bool(false)),
            _ => None,
        },
        ParamType::Int { .. } => trimmed.parse::<i64>().ok().map(JsonValue::Int),
        ParamType::Float => trimmed.parse::<f64>().ok().map(JsonValue::Float),
        ParamType::Str | ParamType::Enum(_) | ParamType::Path { .. } => {
            Some(JsonValue::Str(trimmed.to_string()))
        }
        _ => None,
    }
}

fn truncate_inline(s: &str, max_chars: usize) -> String {
    let single_line: String = s
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    if single_line.chars().count() <= max_chars {
        single_line
    } else {
        let mut out: String = single_line.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ToolAnnotations, ToolSource};

    #[test]
    fn compact_compiler_achieves_large_token_compression_vs_json_schema() {
        let tool = ToolDescriptor::new(
            "github",
            "create_pr",
            "1.0.0",
            "Open a pull request on GitHub from a pushed feature branch into base branch",
            vec![
                ParamSpec::required("repo", ParamType::Str, "Owner/repo slug e.g. acme/app"),
                ParamSpec::required("title", ParamType::Str, "Pull request title"),
                ParamSpec::required("head", ParamType::Str, "Source feature branch name"),
                ParamSpec::optional("base", ParamType::Str, Some("\"main\""), "Target base branch"),
                ParamSpec::optional("draft", ParamType::Bool, Some("false"), "Create as draft PR"),
                ParamSpec::optional(
                    "format",
                    ParamType::Enum(vec!["concise".to_string(), "detailed".to_string()]),
                    Some("\"concise\""),
                    "Response detail level",
                ),
            ],
            "PrResult",
            ToolAnnotations::external_write(),
            ToolSource::Mcp {
                server: "github".to_string(),
            },
        )
        .with_preconditions(&["auth:github", "git:branch_pushed"])
        .with_anti_patterns(&["list issues or review existing PR"]);

        let compiled = compile_tool(&tool, CompileOptions::default());
        assert!(
            compiled.compression_ratio >= 0.40,
            "expected >=40% compression, got {:.1}% ({} vs {})",
            compiled.compression_ratio * 100.0,
            compiled.compact_tokens,
            compiled.verbose_json_tokens
        );
    }

    #[test]
    fn canonicalizer_fixes_slm_glitches_and_blocks_traversal() {
        let tool = ToolDescriptor::new(
            "fs",
            "read_file",
            "1.0.0",
            "Read workspace file",
            vec![
                ParamSpec::required("path", ParamType::Path { absolute_only: true }, "File path"),
                ParamSpec::optional(
                    "limit",
                    ParamType::Int {
                        min: Some(1),
                        max: Some(2000),
                    },
                    Some("200"),
                    "Max lines",
                ),
                ParamSpec::optional(
                    "mode",
                    ParamType::Enum(vec!["concise".to_string(), "detailed".to_string()]),
                    Some("\"concise\""),
                    "Mode",
                ),
            ],
            "FileContent",
            ToolAnnotations::read_only_local(),
            ToolSource::Native,
        );

        let mut raw = BTreeMap::new();
        raw.insert("path".to_string(), JsonValue::Str("./src/main.rs".to_string()));
        raw.insert("limit".to_string(), JsonValue::Str("500".to_string()));
        raw.insert("mode".to_string(), JsonValue::Str("DETAILED".to_string()));

        let res = canonicalize_and_validate(&tool, &raw, "/workspace/app");
        assert!(res.is_ok());
        if let Ok(canon) = res {
            assert_eq!(
                canon.args["path"],
                JsonValue::Str("/workspace/app/src/main.rs".to_string())
            );
            assert_eq!(canon.args["limit"], JsonValue::Int(500));
            assert_eq!(canon.args["mode"], JsonValue::Str("detailed".to_string()));
            assert_eq!(canon.coercions_applied.len(), 3);
        }

        let mut evil = BTreeMap::new();
        evil.insert("path".to_string(), JsonValue::Str("../../etc/passwd".to_string()));
        assert!(matches!(
            canonicalize_and_validate(&tool, &evil, "/workspace/app"),
            Err(LatticeError::ValidationFailed { .. })
        ));
    }
}

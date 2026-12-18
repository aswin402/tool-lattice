# ToolLattice developer & benchmark task runner (powered by Forge + Just)
set shell := ["bash", "-euo", "pipefail", "-c"]

manifest := "tool-lattice/Cargo.toml"
default_model := env_var_or_default("OLLAMA_MODEL", "mivi-lfm25-instruct-exact-bench:latest")
default_host := env_var_or_default("OLLAMA_HOST", "127.0.0.1:11434")

# List all available recipes
default:
    @just --list

# Fast typecheck with Forge backend
check:
    forge check --manifest-path {{manifest}}

# Strict zero-warning Clippy lint across all targets
lint:
    forge clippy --all-targets --manifest-path {{manifest}} -- -D warnings

# Run all unit & OOD stress tests in parallel using Forge fast test runner
test:
    forge test --fast --manifest-path {{manifest}}

# Run full test suite in optimized release mode
test-release:
    forge test --release --manifest-path {{manifest}}

# Build debug binary with Forge
build:
    forge build --manifest-path {{manifest}}

# Build optimized release binary with Forge
build-release:
    forge build --release --manifest-path {{manifest}}

# Watch source changes and re-run fast tests continuously
watch:
    cd tool-lattice && forge watch -x "test --fast"

# Run full offline benchmark suite (7-variant ablation + 60..2500 scale + 10-attack security)
bench:
    forge run --release --manifest-path {{manifest}} -- all

# Run progressive ablation on a catalog of N tools (default: 500)
ablate N="500":
    forge run --release --manifest-path {{manifest}} -- ablate {{N}}

# Run 60 -> 2,500 tool latency & token scaling sweep
scale:
    forge run --release --manifest-path {{manifest}} -- scale

# Run 10-attack zero-trust security kernel & RwLock concurrency benchmark
security:
    forge run --release --manifest-path {{manifest}} -- security

# Inspect per-scenario working-set selections, chains, tokens, and entropy
inspect N="500":
    forge run --release --manifest-path {{manifest}} -- inspect {{N}}

# Live offline SLM-4K multi-hop prerequisite demo out of 500 tools
demo:
    forge run --release --manifest-path {{manifest}} -- demo

# REAL-WORLD TEST A: Head-to-head live SLM/LLM benchmark via Ollama / OpenAI-compatible HTTP
eval-live MODEL=default_model HOST=default_host MODE="all":
    forge run --release --manifest-path {{manifest}} -- eval-live "{{MODEL}}" "{{HOST}}" "{{MODE}}"

# REAL-WORLD TEST A (fast): Run only ToolLattice Native + TSCG regimes against live model
eval-live-lattice MODEL=default_model HOST=default_host:
    forge run --release --manifest-path {{manifest}} -- eval-live "{{MODEL}}" "{{HOST}}" lattice

# REAL-WORLD TEST B: Live model executing REAL OS filesystem/grep/test tools in a temp workspace
eval-workspace MODEL=default_model HOST=default_host:
    forge run --release --manifest-path {{manifest}} -- eval-workspace "{{MODEL}}" "{{HOST}}"

# REAL-WORLD TEST C: Live MCP stdio + Streamable HTTP (SSE) + Proxy-Free UTCP benchmark & rug-pull defense
eval-protocols:
    forge run --release --manifest-path {{manifest}} -- eval-protocols

# REAL-WORLD TEST D: Live 1.2B SLM autonomously fixing a real Rust bug over a real stdio MCP subprocess
eval-mcp-agent MODEL=default_model HOST=default_host:
    forge run --release --manifest-path {{manifest}} -- eval-mcp-agent "{{MODEL}}" "{{HOST}}"

# Inspect release binary size breakdown via Forge
size:
    cd tool-lattice && forge size --release --bin tool-lattice

# Profile build timings via Forge
timings:
    cd tool-lattice && forge timings --release

# Full local CI gate (lint + fast tests + release benchmarks + live local MCP/UTCP protocol checks)
ci: lint test bench eval-protocols

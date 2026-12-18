# `tool-lattice` System Architecture

`tool-lattice` is a **zero-dependency, pure-Rust** mathematical tool management engine designed to drop into any AI agent harness (CLI coding agents, daemon agents, multi-tenant orchestrators, or edge/local SLM runtimes).

---

## 6-Layer Architecture Overview

```mermaid
flowchart TB
    subgraph L1["Layer 1 — Zero-Trust Registry & Supply-Chain Pinning (registry.rs, crypto.rs, security.rs)"]
        R1["3-Stage MCP-Guard Ingestion Scanner (Poisoning · BiDi Unicode · Cross-Server Shadowing)"]
        R2["ETDI Canonical SHA-256 Pinning (Rug-Pull Drift Quarantine)"]
        R3["BTree-Ordered Deterministic ToolRegistry + ToolFilter (Deny > Allow) + Sibling Audit"]
    end

    subgraph L2["Layer 2 — Hybrid Index & Online Graph (index.rs, graph.rs)"]
        I1["Inverted-Posting Multi-Field BM25+ + 128-D TDWA Embeddings (Pluggable SemanticEmbedder)"]
        I2["Path-Literal Query Normalizer + Distinguishing-Negation Anti-Pattern Penalty"]
        I3["Markov Tool Transition Graph + Beta-Bernoulli Bayesian Circuit Breaker"]
    end

    subgraph L3["Layer 3 — Formal Logic & Goldilocks Optimizer (logic.rs, goldilocks.rs)"]
        G1["WorldState Precondition Lattice + MiniScope Hierarchy + Lazy Horn-Clause Backward Chaining"]
        G2["Clause + Aspect Submodular Facility Location + Jevons-Invariant Cognitive Penalty"]
        G3["Atomic Prerequisite Bundles + Dynamic Ready-Frontier Gating F*(S*, W) + Opaque Lock Banner"]
    end

    subgraph L4["Layer 4 — Compact Compiler & Two-Plane KV-Cache Wire (compiler.rs, wire.rs, json_parse.rs)"]
        W1["Deterministic TSCG Frontier Compiler (~60% Compression) + Universal Polyglot Call Parser"]
        W2["Plane 0: SHA-256 Pinned Immutable Core Prefix (WireCommitment -> 100% KV-Cache Hit Rate)"]
        W3["Plane 1: Append-Only SessionEventLog + surfaceOp Projection + V3.2 Turn-Scoped Reasoning"]
    end

    subgraph L5["Layer 5 — Argument Canonicalizer & Security Kernel (compiler.rs, security.rs)"]
        S1["SLM-Friendly Canonicalizer (Bare-Name Resolve · Singleton Unwrap · Read-Only Cap Clamp · Path Guard)"]
        S2["Monotonic Argument Policy Engine (Deny > Ask > Allow · Progent Freeze)"]
        S3["IFC Product Lattice + Opaque $ref_N Handles (Lethal Trifecta Defense)"]
    end

    subgraph L6["Layer 6 — Lock-Partitioned Concurrency & Telemetry (scheduler.rs, harness.rs)"]
        E1["RwLock Partitioned Scheduler (Parallel Shared-Read Batches / Exclusive Serial Writes)"]
        E2["Directional Truncation (Head / Tail / Middle-Out) + Lossless Raw Event-Log Spill"]
        E3["Online Feedback Loop (Update Markov Graph, Bayesian Health & WorldState Effects)"]
    end

    L1 --> L2 --> L3 --> L4 --> L5 --> L6
    L6 -.->|"Outcomes & Effects"| L2
```

---

## Two-Plane KV-Cache Wire Protocol

Standard dynamic Tool-RAG mutates the top-level `tools[]` JSON array on every turn, destroying provider prompt caches (`5.6%` hit rate in our 18-turn benchmark). `tool-lattice` splits the wire format into two strictly decoupled planes:

```text
┌─────────────────────────────────────────────────────────────────────────┐
│ PLANE 0 — IMMUTABLE STATIC PREFIX (SHA-256 Pinned in WireCommitment)    │
│  • Static system prompt (no volatile timestamps!)                       │
│  • Sorted core primitives (e.g., fs.read_file, fs.write_file)           │
│  • 3 fixed bridge tools: lattice.discover / lattice.inspect / exec      │
│  ==> BYTE-IDENTICAL ACROSS ALL TURNS -> 100.0% KV-CACHE PREFIX HIT RATE │
├─────────────────────────────────────────────────────────────────────────┤
│ PLANE 1 — APPEND-ONLY TAIL (SessionEventLog + surfaceOp Projection)     │
│  • Turn 1: [USER] + [WORKING_SET compact TSCG + PREREQUISITE ORDER]     │
│  • Turn 1: <think>intra-turn reasoning retained</think> + tool results  │
│  • Turn 2: [USER] (Turn-1 <think> pruned; tool facts + raw log intact!) │
│  • Compaction: surfaceOp::Replace(start, end, summary) — 100% lossless  │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Compact Wire Grammar Comparison (Verbose JSON vs. TSCG)

**Verbose OpenAI/MCP JSON Schema (~166 tokens for 1 tool):**
```json
{"function":{"description":"Open a new GitHub pull request from a pushed branch into the target base branch","name":"github.create_pr","parameters":{"properties":{"base":{"description":"Base branch","type":"string"},"head":{"description":"Source branch","type":"string"},"repo":{"description":"Owner/repo","type":"string"},"title":{"description":"PR title","type":"string"}},"required":["repo","title","head"],"type":"object"}},"type":"function"}
```

**`tool-lattice` Compact TSCG Wire Format (~60 tokens, carrying MORE actionable guidance):**
```text
github.create_pr(repo:str,title:str,head:str,base?:str="main")->PullRequest # Open a new GitHub pull request from a pushed branch into the target base branch [PRE:auth:github,git:branch_pushed] [NOT:search existing issues; review pull request]
PREREQUISITE ORDER:
  github.authenticate -> git.commit -> git.push -> github.create_pr
```

---

## Module Map

| Module | Responsibility |
| :--- | :--- |
| `src/types.rs` | Canonical `JsonValue`, `ToolDescriptor`, `WorldState`, `ContextBudget`, `SecurityLabel` lattice |
| `src/crypto.rs` | Pure-Rust FIPS 180-4 SHA-256, RFC 8259 deterministic JSON escaping, FNV-1a feature hashing |
| `src/error.rs` | Typed zero-unwrap `LatticeError` enum with actionable self-correction hints |
| `src/registry.rs` | Deterministic `BTreeMap` registry, ETDI SHA-256 rug-pull pinning, `ToolFilter`, offline sibling audit |
| `src/index.rs` | Inverted-posting multi-field BM25+, Confidence-Scaled Adaptive Hybrid Fusion, CountSketch TDWA embedder, clause splitter, distinguishing negation |
| `src/embedders.rs` | Pluggable 256-D `SemanticConceptEmbedder` (WASM-native, independent subspace L2 norm) + cached live `OllamaNeuralEmbedder` (`/api/embed` + `/api/embeddings`) |
| `src/logic.rs` | Symbolic precondition lattice, `MiniScope` subsumption, bounded Horn-clause backward chaining |
| `src/graph.rs` | Online Markov transition graph + Beta-Bernoulli Bayesian circuit breaker + JSON state serialization |
| `src/online_learning.rs` | Dynamic-dimension Online Metric-Learning Alignment (`OnlineToolAligner`: EMA centroids, diagonal triplet metric, OOV-IDF aliases, JSON persistence) |
| `src/goldilocks.rs` | Clause-aware Jevons-invariant submodular optimizer + Dynamic Ready-Frontier Gating `F*(S*, W)` |
| `src/compiler.rs` | Deterministic TSCG frontier compiler, Universal Polyglot Call Parser, unambiguous bare-name resolver, safety-stratified canonicalizer |
| `src/codemode.rs` | Sandboxed `lattice.exec` Code-Mode VM (DSL + JSON DAG, `RwLock` parallel blocks, `$var` IFC taint tracking, WASM-compatible timers, hard step/byte/time limits) |
| `src/ffi.rs` | Panic-safe C-ABI FFI surface (`libtool_lattice.so`, C99 header `include/tool_lattice.h`, unified state export/import, Python 3 `ctypes` demo) |
| `src/json_parse.rs` | Zero-dependency strict RFC 8259 & lenient SLM JSON parser (regex escapes, trailing commas) |
| `src/http_client.rs` | Zero-dependency pure-Rust HTTP/1.1 client (`TcpStream`, single-buffer writes, chunked, SSE `data:` frame extraction, RFC 3986 percent-encoding) |
| `src/mcp.rs` | Native MCP `2025-03-26` client (`McpStdioClient` + `McpStreamableHttpClient` JSON/SSE), schema/annotation converter, zero-trust `sync_descriptors_into_lattice`, built-in `mcp-serve-stdio` server |
| `src/utcp.rs` | Proxy-free UTCP JSON manual loader (`/.well-known/utcp`) & direct HTTP/CLI executor (`UtcpExecutor`) |
| `src/wire.rs` | Plane-0 `WireCommitment`, Plane-1 append-only `SessionEventLog`, `surfaceOp`, directional truncation |
| `src/security.rs` | 3-stage `MCP-Guard` poisoning scanner (`scan_untrusted_text`), IFC taint + opaque `$ref_N` / `$child_` handles, `Progent` monotonic policy, `MiniScope` capability lattice meet (`scope_meet`) & `PolicyEngine::derive_child` |
| `src/delegation.rs` | Role-scoped multi-agent `MiniScope` sub-harnesses (`ChildRoleSpec`, `DelegatedAgent`, `spawn_child`, `ingest_child_outcome`), cross-agent IFC taint conservation & verified-only learning merge-back (WASM-native) |
| `src/skills.rs` | Zero-trust progressive `SKILL.md` disclosure loader (`SkillCatalog`, YAML frontmatter + `## Section` parser, `MCP-Guard` + `ETDI` SHA-256 tamper pinning, L0→L1→L2 hydration, native directory scanner) |
| `src/server.rs` | Standalone zero-dep `tool-lattice serve` MCP `2025-03-26` Streamable HTTP (`POST /mcp`, 4 KV-stable bridge meta-tools) + REST control-plane daemon (`/health`, `/v1/*`, `/v1/audit`, `/v1/federation/resync`) |
| `src/federation.rs` | Declarative `tool-lattice.json` multi-backend federation hub (`FederatedHub`: live MCP `stdio`, MCP HTTP SSE, UTCP Direct HTTP, `SKILL.md` dirs, frozen policies, hot-resync rug-pull route revocation) |
| `src/audit.rs` | Tamper-evident SHA-256 hash-chained JSONL security & telemetry `AuditLog` (`verify_chain`, `verify_jsonl`, native append-only file sink, WASM-native core) |
| `src/approval.rs` | Cryptographic human-in-the-loop `ApprovalStore` (argument-pinned SHA-256 commitments, single-use tokens, zero parameter-swap/replay, `Deny > Ask` dominance, WASM-native) |
| `src/prefetch.rs` | Markov speculative read-only prefetch cache (`SpeculativePrefetchCache`, 6-point safety gate, O(1) `write_epoch` coherence invalidation, native async background prefetcher) |
| `src/telemetry.rs` | Zero-dependency OpenTelemetry OTLP/HTTP JSON trace collector & exporter (`resourceSpans[].scopeSpans[].spans[]`, WASM-native serializer + native `flush_http`) |
| `src/wasm_api.rs` | Zero-dependency WebAssembly linear-memory Edge ABI (`tl_wasm_*`, `include/tool_lattice_wasm.d.ts`, `examples/wasm_edge_demo.mjs` — `361.7 KB` live executable `.wasm`) |
| `src/scheduler.rs` | `RwLock` lock-partitioned parallel-read / exclusive-write batch scheduler (with deterministic single-threaded `wasm32` fallback) |
| `src/harness.rs` | Unified `ToolLattice` facade (`with_embedder`, `with_shared_embedder`, `execute_calls_labeled`, `execute_single_with_approval`, `export_learned_state_json` / `import_learned_state_json`) |
| `src/bench.rs` | Reproducible 7-variant offline ablation suite, 60→2,500-tool scaling benchmark, 10-attack security suite |
| `src/live_eval.rs` | Live Ollama/OpenAI 5-regime SLM/LLM benchmark (`eval-live`) + real OS workspace evaluator (`eval-workspace`) |
| `src/protocol_eval.rs` | Multi-protocol live benchmark (`eval-protocols`: MCP `stdio` + Streamable HTTP SSE + UTCP Direct + live rug-pull test) & 4-turn autonomous live SLM MCP bug-fix loop (`eval-mcp-agent`) |
| `src/online_codemode_eval.rs` | Online org-jargon adaptation benchmark (`eval-online`) + sandboxed Code-Mode offline & live 1.2B SLM suites (`eval-codemode`, `eval-codemode-live`) |
| `src/embedder_eval.rs` | Pluggable embedder comparison (`eval-embedders`) + live 1.2B SLM 6-task zero-overlap paraphrase benchmark (`eval-live-paraphrase`) |
| `src/v006_eval.rs` | Multi-agent delegation (`eval-delegation`), progressive `SKILL.md` (`eval-skills`), live router daemon (`eval-server`), and live 1.2B SLM end-to-end (`eval-live-v006`) suites |
| `src/v007_eval.rs` | Declarative multi-backend federation (`eval-federation`) & live 1.2B SLM cross-protocol MCP `stdio` + UTCP Direct (`eval-live-v007`) suites |
| `src/v008_eval.rs` | Cryptographic HITL approvals (`eval-approvals`), Markov speculative prefetch (`eval-prefetch`), live OTLP collector (`eval-telemetry`), and live 1.2B SLM end-to-end (`eval-live-v008`) suites |

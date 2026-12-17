# `tool-lattice` — Mathematical Tool Management Engine for AI Agent Harnesses

> **Pure, zero-dependency Rust engine** solving the *"too many tools vs. too few tools"* paradox mathematically—delivering **identical 100% task survival parity for both 4K-context SLMs and 128K-context frontier LLMs** with **0.68 ms** selection latency, **99.86%–99.97%** token savings, **100%** KV-cache prefix stability, and **100%** attack blocking.

---

## Why `tool-lattice`?

Existing agent harnesses fail at opposite extremes:
- **Too Many Tools (`DumpAll`):** Dumping 500 MCP schemas burns **112,587 tokens/turn**, collapses precision to **0.5%**, and destroys 4K/8K SLMs (0% survival).
- **Too Few Tools (`Minimal3`):** Restricting to 3 raw primitives drops essential recall to **12.2%**, forcing fragile shell improvisation that breaks SLMs.
- **Naive Top-K RAG (`NaiveTopK`):** Fixed $k=10$ injects distractors on simple queries (**39.5% trap leakage**), misses zero-lexical-overlap prerequisites (**66.7%**), and mutates `tools[]` every turn—shattering KV-caches (**5.6% hit rate**).

`tool-lattice` replaces heuristics with **six composable mathematical & systems layers**:
1. **Zero-Trust Registry (`ETDI` + `MCP-Guard`)** — 3-stage ingestion poisoning/shadowing scanner + SHA-256 rug-pull pinning.
2. **Multi-Field TDWA-BM25+ & Distinguishing-Negation Index** — Inverted-posting hybrid retrieval + path-literal normalization + anti-pattern suppression without shared-noun self-sabotage.
3. **Formal Precondition Lattice & Horn-Clause Backward Chaining** — Masks impossible tools before scoring and deterministically pulls missing multi-hop prerequisites (even with zero shared keywords!).
4. **Clause-Aware, Jevons-Invariant Goldilocks Optimizer** — Submodular Clause+Aspect Facility Location + pairwise sibling confusion + Shannon decision entropy + schema-invariant cognitive branching penalty + Leskovec Step-1 anchor + online Markov/Bayesian circuit breaker.
5. **Compact TSCG Compiler, Canonicalizer & Two-Plane KV-Cache Wire** — ~60% schema compression + SLM glitch auto-coercion + immutable Plane-0 `WireCommitment` + lossless append-only `SessionEventLog` (`surfaceOp` + V3.2 turn-scoped reasoning retention).
6. **IFC Security Kernel & `RwLock` Concurrency Scheduler** — Product-lattice taint tracking + opaque `$ref_N` handles + `Progent` monotonic policies + parallel-read / exclusive-write batch scheduling.

---

## Verified Benchmark Results (500-Tool Catalog, 18 Realistic Scenarios)

Reproduce directly via `cargo run --release -- all`:

| Variant | Avg `|S|` | Simple / Complex | Tok/Turn | Recall% | Prec% | F1% | Prereq% | Trap% | 4K / 8K / 128K Surv% | Entropy | KV-Cache% | Lat (µs) |
| :--- | ---: | :---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: | ---: |
| 1. Baseline-A: DumpAll (Too Many) | 500.0 | 500.0 / 500.0 | 112,587 | 100.0 | 0.5 | 0.9 | 100.0 | 100.0 | 0.0 / 0.0 / 0.0 | 5.99 | 100.0 | 3,961 |
| 2. Baseline-B: Minimal3 (Too Low) | 3.0 | 3.0 / 3.0 | 547 | 12.2 | 7.4 | 8.6 | 0.0 | 10.5 | 0.0 / 5.6 / 5.6 | 1.00 | 100.0 | 197 |
| 3. Baseline-C: NaiveTopK (k=10) | 10.0 | 10.0 / 10.0 | 1,686 | 94.4 | 21.7 | 33.4 | 66.7 | 39.5 | 0.0 / 0.0 / 88.9 | 1.28 | 5.6 | 113 |
| 4. Iter-2: Hybrid-TDWA-TopK (k=8) | 8.0 | 8.0 / 8.0 | 1,315 | 94.4 | 27.1 | 39.6 | 66.7 | 10.5 | 0.0 / 0.0 / 88.9 | 1.33 | 5.6 | 265 |
| 5. Iter-3: +LogicLattice (k=8) | 8.0 | 8.0 / 8.0 | 1,273 | 100.0 | 29.2 | 42.7 | 100.0 | 5.3 | 0.0 / 0.0 / 100.0 | 1.30 | 5.6 | 475 |
| 6. Iter-4: +Goldilocks (Verbose) | 2.4 | 1.0 / 4.2 | 386 | 100.0 | 98.1 | 98.9 | 100.0 | 0.0 | 72.2 / 100.0 / 100.0 | 0.59 | 5.6 | 815 |
| **7. Iter-5/6: ToolLattice-Full** | **2.4** | **1.0 / 4.2** | **163** | **100.0** | **98.1** | **98.9** | **100.0** | **0.0** | **100.0 / 100.0 / 100.0** | **0.59** | **100.0** | **824** |

- **2,500-Tool Scale:** **1.44 ms** P50 selection latency, **157 tokens/turn** vs. 582,237 DumpAll (**99.97% saved**).
- **Security Kernel:** **10/10** adversarial attacks blocked (**0% ASR**), **0/60** benign false positives.
- **RwLock Scheduler:** **2.46×** speedup on parallel reads + serialized writes.

---

## Quickstart

```bash
# Run all unit tests + out-of-distribution generalization & stress tests
cargo test --release

# Run full 7-variant ablation + 60..2500 scale stress + 10-attack security benchmark
cargo run --release -- all

# Inspect per-scenario selection diagnostics, chains, tokens, and entropy
cargo run --release -- inspect 500

# Live SLM-4K multi-hop prerequisite demo out of 500 tools
cargo run --release -- demo
```

---

## Documentation

- [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — 6-layer system architecture, Two-Plane KV-Cache protocol, module map
- [`docs/MATHEMATICS.md`](docs/MATHEMATICS.md) — Formal equations, submodular proofs, lattices, complexity analysis
- [`docs/EXPERIMENT_LOG.md`](docs/EXPERIMENT_LOG.md) — Chronological Round 1 → Round 5 findings, disproved hypotheses, and empirical improvements
- [`../RESEARCH.md`](../RESEARCH.md) — Parent multi-agent research synthesis across 10+ AI agents, 27+ OSS projects, 39 papers, and 25 engineering blogs
- [`../CHANGELOG.md`](../CHANGELOG.md) — Release history (`v0.0.1`)

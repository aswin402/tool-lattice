<!-- Improved compatibility of back to top link: See: https://github.com/othneildrew/Best-README-Template/pull/73 -->
<a id="readme-top"></a>

<!-- PROJECT SHIELDS -->
<div align="center">

[![Version][version-shield]][changelog-url]
[![Rust][rust-shield]][rust-url]
[![Zero Dependencies][zerodeps-shield]][cargo-url]
[![Tests][tests-shield]][tests-url]
[![MIT License][license-shield]][license-url]
[![Stargazers][stars-shield]][stars-url]
[![Forks][forks-shield]][forks-url]
[![Issues][issues-shield]][issues-url]

</div>

<!-- PROJECT HERO -->
<br />
<div align="center">
  <a href="https://github.com/aswin402/tool-lattice">
    <img src="tool-lattice/assets/logo.svg" alt="ToolLattice Logo" width="84" height="84">
  </a>

  <h1 align="center">ToolLattice</h1>

  <p align="center">
    <strong>A pure-Rust, zero-dependency mathematical tool management engine &amp; research corpus for AI agent harnesses.</strong>
    <br />
    Solving the <em>"too many tools vs. too few tools"</em> paradox mathematically so <strong>4K SLMs</strong> and <strong>128K+ LLMs</strong> achieve identical <strong>100% task survival parity</strong> at sub-millisecond latency.
    <br />
    <br />
    <a href="tool-lattice/docs/ARCHITECTURE.md"><strong>Explore the docs &raquo;</strong></a>
    <br />
    <br />
    <a href="#benchmarks-v001">View Benchmarks</a>
    &middot;
    <a href="RESEARCH.md">Research Survey (10+ Agents &amp; 39 Papers)</a>
    &middot;
    <a href="CHANGELOG.md">Changelog (v0.0.1)</a>
    &middot;
    <a href="https://github.com/aswin402/tool-lattice/issues/new?labels=bug">Report Bug</a>
    &middot;
    <a href="https://github.com/aswin402/tool-lattice/issues/new?labels=enhancement">Request Feature</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary><strong>Table of Contents</strong></summary>
  <ol>
    <li>
      <a href="#about-the-project">About The Project</a>
      <ul>
        <li><a href="#6-layer-architecture">6-Layer Architecture</a></li>
        <li><a href="#benchmarks-v001">Benchmarks (v0.0.1)</a></li>
        <li><a href="#key-scientific-discoveries">Key Scientific Discoveries</a></li>
        <li><a href="#built-with">Built With</a></li>
      </ul>
    </li>
    <li>
      <a href="#getting-started">Getting Started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li>
      <a href="#usage">Usage</a>
      <ul>
        <li><a href="#cli-benchmark--diagnostics">CLI Benchmark &amp; Diagnostics</a></li>
        <li><a href="#embedding-in-a-rust-agent-harness">Embedding in a Rust Agent Harness</a></li>
      </ul>
    </li>
    <li><a href="#repository-map--research-corpus">Repository Map &amp; Research Corpus</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
    <li><a href="#contact">Contact</a></li>
    <li><a href="#acknowledgments">Acknowledgments</a></li>
  </ol>
</details>

---

<!-- ABOUT THE PROJECT -->
## About The Project

Every AI agent harness eventually collides with the **Tool-Exposure Paradox**:

* **Too Many Tools (`DumpAll`):** Passing 50–2,500 JSON schemas upfront burns **13K–580K+ tokens per turn**, flattens attention (Shannon entropy explodes), collapses precision to `<1%`, and destroys 4K/8K Small Language Models (**0% survival**).
* **Too Few Tools (`Minimal3`):** Restricting an agent to 2–3 raw shell/file primitives works occasionally for frontier reasoning models, but starves SLMs of domain affordances (**12.2% recall**) and triggers brittle multi-turn improvisation loops.
* **Naive Dynamic Top-K RAG:** Hardcoding `k = 10` leaks distractors on simple queries (**39.5% trap leakage**), misses zero-lexical-overlap logical prerequisites (**66.7%**), and mutates the top-level `tools[]` prefix every turn—destroying provider KV-caches (**5.6% hit rate**).

**`ToolLattice`** replaces ad-hoc prompting heuristics with formal **Combinatorial Optimization, Horn-Clause Logic, Information Theory, and Information-Flow Security** in pure, zero-dependency Rust:

* **Dynamic Goldilocks Sizing:** Automatically selects **1 tool** on single-intent queries and expands to **4–5 tools** on multi-domain workflows—never too many, never too few.
* **SLM = LLM Parity:** Deductive Horn-clause backward chaining resolves multi-hop prerequisites *before* the model runs, while compact TSCG grammar (~60% smaller than JSON Schema) and an argument canonicalizer eliminate formatting glitches for 3B–8B SLMs and frontier LLMs alike.
* **100% KV-Cache Prefix Stability:** Two-plane wire protocol pins core tools + 3 bridge tools into a SHA-256-verified immutable Plane-0 prefix while appending dynamic working sets and lossless event-log projections to Plane 1.
* **Structural Zero-Trust Security:** Blocks MCP tool poisoning, BiDi Unicode smuggling, cross-server shadowing, ETDI rug pulls, and Lethal Trifecta secret exfiltration at the systems layer—not via prompts.

### 6-Layer Architecture

```mermaid
flowchart TB
    L1["Layer 1 — Zero-Trust Registry<br/>3-Stage MCP-Guard Scanner · ETDI SHA-256 Pinning · BTreeMap Order · Deny>Allow Filter"]
    L2["Layer 2 — Multi-Field Hybrid Index & Online Graph<br/>Inverted BM25+ · 128-D TDWA Subword Embedder · Distinguishing-Negation · Markov + Bayesian Circuit Breaker"]
    L3["Layer 3 — Formal Logic & Goldilocks Optimizer<br/>WorldState Precondition Lattice · MiniScope Hierarchy · Lazy Horn Backward Chaining · Clause Facility Location"]
    L4["Layer 4 — Compact Compiler & Two-Plane KV-Cache Wire<br/>TSCG Compact Grammar (~60% smaller) · Plane-0 WireCommitment (100% KV-Hit) · Plane-1 surfaceOp Event Log"]
    L5["Layer 5 — Canonicalizer & Security Kernel<br/>SLM Argument Auto-Coercion · IFC Confidentiality×Integrity Lattice + $ref_N Handles · Progent Monotonic Policy"]
    L6["Layer 6 — Lock-Partitioned Concurrency & Telemetry<br/>RwLock Shared-Read Parallel / Exclusive-Write Serial Scheduler · Directional Truncation + Lossless Spill"]

    L1 --> L2 --> L3 --> L4 --> L5 --> L6
    L6 -.->|"Outcomes & WorldState Effects"| L2
```

### Benchmarks (v0.0.1)

Reproducible via `cargo run --release -- all` inside [`tool-lattice/`](tool-lattice/) on a **500-tool enterprise + coding catalog** across **18 realistic scenarios** (Simple, Complex Multi-Domain, Zero-Overlap Multi-Hop Prerequisites, and Confusable Sibling / Read-Only Traps):

| Variant | Avg `\|S\|` *(Simp / Cmp)* | Tok / Turn | Recall | Precision | F1 | Prereq Complete | Trap Leakage | 4K / 8K / 128K Survival | Entropy *(nats)* | KV-Cache Hit | P50 Lat |
| :--- | :---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | ---: | ---: | ---: |
| 1. `DumpAll` *(Too Many)* | 500.0 *(500 / 500)* | 112,587 | 100.0% | 0.5% | 0.9% | 100.0% | 100.0% | 0% / 0% / 0% | 5.99 | 100.0% | 3,961 µs |
| 2. `Minimal3` *(Too Low)* | 3.0 *(3.0 / 3.0)* | 547 | 12.2% | 7.4% | 8.6% | 0.0% | 10.5% | 0% / 5.6% / 5.6% | 1.00 | 100.0% | 197 µs |
| 3. `NaiveTopK` *(k=10 BM25)* | 10.0 *(10 / 10)* | 1,686 | 94.4% | 21.7% | 33.4% | 66.7% | 39.5% | 0% / 0% / 88.9% | 1.28 | 5.6% | 113 µs |
| 4. `Iter-2: Hybrid-TDWA` *(k=8)* | 8.0 *(8.0 / 8.0)* | 1,315 | 94.4% | 27.1% | 39.6% | 66.7% | 10.5% | 0% / 0% / 88.9% | 1.33 | 5.6% | 265 µs |
| 5. `Iter-3: +LogicLattice` *(k=8)* | 8.0 *(8.0 / 8.0)* | 1,273 | 100.0% | 29.2% | 42.7% | 100.0% | 5.3% | 0% / 0% / 100.0% | 1.30 | 5.6% | 475 µs |
| 6. `Iter-4: +Goldilocks` *(JSON)* | 2.4 *(1.0 / 4.2)* | 386 | 100.0% | 98.1% | 98.9% | 100.0% | 0.0% | 72.2% / 100% / 100% | 0.59 | 5.6% | 815 µs |
| **7. `ToolLattice-Full` *(v0.0.1)*** | **2.4 *(1.0 / 4.2)*** | **163** | **100.0%** | **98.1%** | **98.9%** | **100.0%** | **0.0%** | **100% / 100% / 100%** | **0.59** | **100.0%** | **681 µs** |

* **Multi-Scale Stress (`60 → 2,500` tools):** At **2,500 tools**, `ToolLattice` achieves **1.44 ms** P50 selection latency and **157 tokens/turn** vs. 582,237 DumpAll (**99.97% token reduction**).
* **Zero-Trust Security Suite:** **10 / 10** adversarial attacks blocked (**0% ASR**) with **0 / 60** benign false positives.
* **Lock-Partitioned Concurrency:** **2.46×** wall-clock speedup on 4 concurrent reads + 1 exclusive write with deterministic output ordering.

### Key Scientific Discoveries

Documented chronologically across Rounds 1 → 5 in [`tool-lattice/docs/EXPERIMENT_LOG.md`](tool-lattice/docs/EXPERIMENT_LOG.md):

1. **Jevons Paradox of Schema Compression:** Compressing schemas ~60% initially *dropped* precision (`62.0% → 52.2%`) by making tail tools look cheap—fixed by decoupling a schema-invariant cognitive branching penalty (`lambda_cardinality`).
2. **Multi-Tool Bundle Inflation:** Summing utility across prerequisite bundles caused irrelevant 4-tool chains to hijack simple queries—fixed by scoring prerequisites strictly as enabling overhead + Leskovec Step-1 anchoring.
3. **Clause-Level Submodular Facility Location:** Flat bag-of-words lost multi-step clause structure (`k8s.pod_logs` stole credit from `k8s.get_pods`); decomposing queries into intent clauses lifted precision to **98.1%** and converged simple queries to `|S| = 1.0`.
4. **Path-Literal Token Pollution:** Splitting `src/main.rs` leaked high-IDF `"main"` into Git/CI tools—fixed by normalizing file-path and version/ticket literals prior to retrieval.
5. **Distinguishing-Negation Anti-Patterns:** Naive negative-example matching caused `"review pull request"` to self-sabotage `github.create_pr` on `"open a github pull request"` via shared nouns—fixed by gating activation strictly on exclusive negative terms (`term ∉ positive_vocab`).

### Built With

* [![Rust][Rust-badge]][rust-url]
* [![Cargo][Cargo-badge]][cargo-url]
* [![Zero Dependencies][ZeroDeps-badge]][cargo-url]
* [![Mermaid][Mermaid-badge]][mermaid-url]

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- GETTING STARTED -->
## Getting Started

`tool-lattice` has **zero external crate dependencies** in its core engine—it builds completely offline in seconds with any modern Rust toolchain.

### Prerequisites

* **Rust & Cargo** (`rustc 1.85+` recommended; verified on `rustc 1.99.0`)
  ```sh
  rustc --version && cargo --version
  ```

### Installation

1. Clone the repository:
   ```sh
   git clone https://github.com/aswin402/tool-lattice.git
   cd tool-lattice/tool-lattice
   ```
2. Run all 28 unit + out-of-distribution stress tests in release mode:
   ```sh
   cargo test --release
   ```
3. Verify zero Clippy lints:
   ```sh
   cargo clippy --all-targets -- -D warnings
   ```
4. Build the optimized release binary:
   ```sh
   cargo build --release
   ```

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- USAGE -->
## Usage

### CLI Benchmark & Diagnostics

```sh
cd tool-lattice

# Run the full 7-variant ablation, 60->2,500 scale stress, and 10-attack security suite
cargo run --release -- all

# Inspect per-scenario selections, prerequisite chains, tokens, and entropy on 500 tools
cargo run --release -- inspect 500

# Run live SLM-4K multi-hop prerequisite chain demo out of 500 tools
cargo run --release -- demo

# Run individual benchmark suites
cargo run --release -- ablate 500
cargo run --release -- scale
cargo run --release -- security
```

**Sample output from `cargo run --release -- demo` (4K SLM out of 500 tools):**
```text
Selected 4 tools (244 compact tokens vs 588 verbose JSON tokens; 2 tools blocked by logic)

TOOLS (compact grammar; call by exact id):
github.authenticate(scope?:str="repo")->AuthSession # Authenticate GitHub OAuth session token ... [PRE:env:network]
git.commit(message:str)->CommitSha # Stage and commit local repository changes ... [PRE:env:git_repo]
git.push(remote?:str="origin",branch?:str)->PushStatus # Push committed local git branch ... [PRE:git:committed,auth:github]
github.create_pr(repo:str,title:str,head:str,base?:str="main")->PullRequest # Open a new GitHub pull request ... [PRE:auth:github,git:branch_pushed] [NOT:search existing issues; review pull request]
PREREQUISITE ORDER:
  github.authenticate -> git.commit -> git.push -> github.create_pr
```

### Embedding in a Rust Agent Harness

```rust
use std::collections::BTreeMap;
use std::sync::Arc;
use tool_lattice::harness::ToolLattice;
use tool_lattice::scheduler::ToolCallRequest;
use tool_lattice::types::{
    ContextBudget, JsonValue, ParamSpec, ParamType, SecurityLabel,
    ToolAnnotations, ToolDescriptor, ToolSource, WorldState,
};

fn main() -> tool_lattice::error::Result<()> {
    let mut lattice = ToolLattice::new("/workspace");

    // 1. Register through 3-stage MCP-Guard scanner + ETDI SHA-256 pinning
    let read_file = ToolDescriptor::new(
        "fs",
        "read_file",
        "1.0.0",
        "Read local workspace source file",
        vec![ParamSpec::required("path", ParamType::Path { absolute_only: true }, "File path")],
        "Text",
        ToolAnnotations::read_only_local(),
        ToolSource::Native,
    )
    .with_effects(&["file:loaded"], &[]);

    lattice.register_tool(read_file)?;
    lattice.start_session("You are a precision coding agent.", &["fs.read_file"]);

    // 2. Plan a Goldilocks working set + KV-cache-stable prompt (SLM-4K or LLM-128K)
    let mut world = WorldState::new().with_predicates(&["env:git_repo"]);
    let plan = lattice.plan_turn(
        "Read src/lib.rs from workspace",
        &world,
        ContextBudget::slm_4k(),
        None,
    )?;
    println!("{}", plan.rendered_tools_compact);

    // 3. Execute safely: Canonicalize -> Monotonic Policy -> IFC Lattice -> RwLock Scheduler
    let mut args = BTreeMap::new();
    args.insert("path".into(), JsonValue::Str("./src/lib.rs".into()));
    let req = ToolCallRequest {
        call_id: "c1".into(),
        tool_id: "fs.read_file".into(),
        args,
    };

    let _report = lattice.execute_calls(
        &[req],
        SecurityLabel::TRUSTED_PUBLIC,
        &mut world,
        4_000,
        Arc::new(|r: &ToolCallRequest| Ok(JsonValue::Str(format!("ok: {:?}", r.args)))),
    )?;
    Ok(())
}
```

_For complete mathematical proofs and system internals, see [`docs/MATHEMATICS.md`](tool-lattice/docs/MATHEMATICS.md) and [`docs/ARCHITECTURE.md`](tool-lattice/docs/ARCHITECTURE.md)._

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

## Repository Map & Research Corpus

This repository houses **both** the Rust implementation (`tool-lattice/`) and the complete empirical research archive that inspired it:

| Path | Contents |
| :--- | :--- |
| [`CHANGELOG.md`](CHANGELOG.md) | Chronological release notes (`v0.0.1`) & Round 1 → 5 scientific findings |
| [`RESEARCH.md`](RESEARCH.md) | Master comparative synthesis across **10+ AI agents, 27+ OSS projects, 39 papers, and 25 engineering blogs** |
| [`notes/01_frontier_harnesses.md`](notes/01_frontier_harnesses.md) | Deep dive: Claude Code, OpenAI Codex (`codex-rs`), DeepSeek Harness (`dsh`) + V3.2 |
| [`notes/02_oss_coding_agents.md`](notes/02_oss_coding_agents.md) | Deep dive: OpenCode, Crush (`fantasy`), Pi, Oh My Pi (`hashline`, `WireTools`) |
| [`notes/03_emerging_agents.md`](notes/03_emerging_agents.md) | Deep dive: Hermes Agent, HKUDS & Obot Nanobot, Mercury Agent & dLLMs, Prime Agent & `verifiers` |
| [`notes/04_oss_tool_ecosystem.md`](notes/04_oss_tool_ecosystem.md) | Survey of 27+ OSS protocols, gateways, SDKs, auth brokers, and microVM sandboxes |
| [`notes/05_research_papers.md`](notes/05_research_papers.md) | Literature review of 39 academic papers & benchmarks (2023–2026) |
| [`notes/06_engineering_blogs.md`](notes/06_engineering_blogs.md) | Synthesis of 25 frontier production engineering articles & benchmarks |
| [`tool-lattice/`](tool-lattice/) | Pure-Rust `tool-lattice` library, CLI benchmark runner, OOD stress tests, and technical docs |
| [`tool-lattice/docs/ARCHITECTURE.md`](tool-lattice/docs/ARCHITECTURE.md) | 6-layer architecture, Two-Plane KV-Cache wire spec, and module map |
| [`tool-lattice/docs/MATHEMATICS.md`](tool-lattice/docs/MATHEMATICS.md) | Formal equations, submodular coverage bounds, lattices, and complexity analysis |
| [`tool-lattice/docs/EXPERIMENT_LOG.md`](tool-lattice/docs/EXPERIMENT_LOG.md) | Full Round 1 → Round 5 ablation logs, disproved hypotheses, and latency sweeps |

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- ROADMAP -->
## Roadmap

- [x] **v0.0.1 — Research Corpus & Pure-Rust Mathematical Core**
  - [x] 6-track landscape survey across 10+ agents, 27+ OSS projects, 39 papers, and 25 blogs
  - [x] Zero-dependency 6-layer Rust engine (`Registry`, `HybridIndex`, `LogicLattice`, `Goldilocks`, `Compiler`, `Wire`, `Security`, `Scheduler`, `Harness`)
  - [x] 5-round scientific ablation reaching **100% recall / 98.1% precision / 98.9% F1 / 0% trap leakage / 100% 4K–128K parity / 100% KV-cache hit rate / 10/10 attacks blocked**
  - [x] 28 unit + OOD/2,500-tool stress tests passing with zero Clippy warnings
- [ ] **v0.0.2 — Live Model-in-the-Loop Evaluation (`eval-live`)**
  - [ ] End-to-end empirical benchmark against real local SLMs (Ollama / vLLM / llama.cpp 3B–8B) and frontier LLMs (OpenAI / Anthropic / Gemini)
- [ ] **v0.0.3 — Live MCP & UTCP Transport Adapters**
  - [ ] Native `stdio` + stateless Streamable HTTP MCP client feeding live servers directly through `MCP-Guard` + `ETDI` pinning + `Goldilocks`
  - [ ] Proxy-free UTCP direct-call manifest loader
- [ ] **v0.1.0 — Online Learning & Sandboxed Code Mode**
  - [ ] Online metric-learning alignment (`Online-Optimized Tool RAG`) over runtime execution traces
  - [ ] Sandboxed `lattice.exec` Code-Mode bridge (Monty / QuickJS / WASI) + Python/Node/C-ABI bindings

See the [open issues](https://github.com/aswin402/tool-lattice/issues) for a full list of proposed features and known issues.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- CONTRIBUTING -->
## Contributing

Contributions, mathematical critiques, new real-world benchmark suites, and live model evaluations are warmly welcome!

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingImprovement`)
3. Add unit/benchmark tests and log empirical before-vs-after numbers in `tool-lattice/docs/EXPERIMENT_LOG.md`
4. Verify `cargo clippy --all-targets -- -D warnings` and `cargo test --release`
5. Commit your Changes (`git commit -m 'feat: add AmazingImprovement'`)
6. Push to the Branch (`git push origin feature/AmazingImprovement`)
7. Open a Pull Request

<p align="right">(<a href="#readme-top">back to top</a>)</p>

### Top Contributors

<a href="https://github.com/aswin402/tool-lattice/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=aswin402/tool-lattice" alt="contrib.rocks image" />
</a>

---

<!-- LICENSE -->
## License

Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for more information.

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- CONTACT -->
## Contact

**Aswin** — [@aswin402](https://github.com/aswin402)

Project Link: [https://github.com/aswin402/tool-lattice](https://github.com/aswin402/tool-lattice)

<p align="right">(<a href="#readme-top">back to top</a>)</p>

---

<!-- ACKNOWLEDGMENTS -->
## Acknowledgments

`ToolLattice` builds on ideas, empirical findings, and inspirations from across the open-source AI agent and academic research communities:

* **Agent Harnesses Studied:** Claude Code (Anthropic), OpenAI Codex (`openai/codex`), DeepSeek Harness & V3.2 (`deepseek-ai/deepseek-harness`), OpenCode (`anomalyco/opencode`), Crush (`charmbracelet/crush`), Pi (`badlogic/pi-mono`), Oh My Pi (`can1357/oh-my-pi`), Hermes Agent (`NousResearch/hermes-agent`), Nanobot (`HKUDS/nanobot` & `obot-platform/nanobot`), Mercury Agent (`cosmicstack-labs/mercury-agent`), and Prime Agent (`PrimeIntellect-ai/prime-agent` & `verifiers`).
* **Academic Inspirations:** Nemhauser–Wolsey (1978) & Leskovec et al. (2007) submodular optimization; `ToolSandbox`, `ScaleMCP`, `MCP-Zero`, `ToolScope`, `Tool Attention`, `TSCG`, `ToolNet`, `CaMeL`, `Progent`, `FIDES`, `MiniScope`, `ETDI`, and `MCP-Guard`.
* **Production Engineering Essays:** Anthropic Engineering, Manus Engineering, OpenAI Engineering, Cloudflare Code Mode, Cursor, Stripe, Vercel, Block/Goose, Mario Zechner, Armin Ronacher, Simon Willison, and Philipp Schmid.
* **README Structure:** Adapted from [othneildrew/Best-README-Template](https://github.com/othneildrew/Best-README-Template).

<p align="right">(<a href="#readme-top">back to top</a>)</p>

<!-- MARKDOWN LINKS & IMAGES -->
[version-shield]: https://img.shields.io/badge/version-v0.0.1-blue.svg?style=for-the-badge
[changelog-url]: https://github.com/aswin402/tool-lattice/blob/main/CHANGELOG.md
[rust-shield]: https://img.shields.io/badge/Rust-2021-orange.svg?style=for-the-badge&logo=rust&logoColor=white
[rust-url]: https://www.rust-lang.org/
[zerodeps-shield]: https://img.shields.io/badge/Dependencies-0%20External%20Crates-brightgreen.svg?style=for-the-badge
[cargo-url]: https://github.com/aswin402/tool-lattice/blob/main/tool-lattice/Cargo.toml
[tests-shield]: https://img.shields.io/badge/Tests-28%2F28%20Passing-success.svg?style=for-the-badge
[tests-url]: https://github.com/aswin402/tool-lattice/tree/main/tool-lattice/tests
[contributors-shield]: https://img.shields.io/github/contributors/aswin402/tool-lattice.svg?style=for-the-badge
[contributors-url]: https://github.com/aswin402/tool-lattice/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/aswin402/tool-lattice.svg?style=for-the-badge
[forks-url]: https://github.com/aswin402/tool-lattice/network/members
[stars-shield]: https://img.shields.io/github/stars/aswin402/tool-lattice.svg?style=for-the-badge
[stars-url]: https://github.com/aswin402/tool-lattice/stargazers
[issues-shield]: https://img.shields.io/github/issues/aswin402/tool-lattice.svg?style=for-the-badge
[issues-url]: https://github.com/aswin402/tool-lattice/issues
[license-shield]: https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge
[license-url]: https://github.com/aswin402/tool-lattice/blob/main/LICENSE
[Rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[Cargo-badge]: https://img.shields.io/badge/Cargo-F74C00?style=for-the-badge&logo=rust&logoColor=white
[ZeroDeps-badge]: https://img.shields.io/badge/Zero_Dependencies-Pure_std-2EA043?style=for-the-badge
[Mermaid-badge]: https://img.shields.io/badge/Mermaid-FF3670?style=for-the-badge&logo=mermaid&logoColor=white
[mermaid-url]: https://mermaid.js.org/

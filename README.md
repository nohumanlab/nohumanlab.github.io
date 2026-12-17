# NoHuman Lab — Outcome Architecture (`nohumanlab.com`)

Sovereign trilingual (EN / TH / 简体中文) static publication and WebAssembly outcome-enforcement instruments for **[NoHuman Lab](https://nohumanlab.com)** (*"We do not predict the future. We author it."*).

## Architecture & Guarantees

- **100% Pure-Std Rust + WebAssembly:** Engineered in Rust (`#![forbid(unsafe_code)]`, `clippy -D warnings`) with **zero external Cargo dependencies**, zero trackers, zero cookies, and zero third-party CDNs.
- **Self-Contained WASM Compiler (`crates/rehoboam-wasm`):** Deterministic pure-`std` WebAssembly binary emitter (`17.0 KB` `rehoboam_ring.wasm`) verified directly inside V8 during `cargo test`.
- **Cryptographic Reproducibility (`MANIFEST.sha256`):** Pure-`std` FIPS 180-4 SHA-256 manifest sealing all 152 served artifacts (`HTML`, `Markdown` mirrors, `llms.txt`, `llms-full.txt`, IndexNow key file, `CSS`, `JS`, `WASM`, `WOFF2`, `WebP`, `PNG`, `SVG`, bundled `PDF`, `_headers`, `_redirects`, trilingual RFC 4287 `feed.xml`, and RFC 9116 `security.txt`).
- **Strict Zero-Inline CSP & HSTS `A+`:** Enforces `default-src 'self'; style-src 'self'; script-src 'self' 'wasm-unsafe-eval'` with zero `'unsafe-inline'`.

## Published Research Dossiers (EN / TH / 简体中文)

Browse the complete trilingual archive at **[nohumanlab.com/posts/](https://nohumanlab.com/posts/)** ([คลังวิจัยภาษาไทย](https://nohumanlab.com/th/posts/) · [简体中文研究档案](https://nohumanlab.com/zh/posts/)) or fetch the LLM-friendly index at **[llms.txt](https://nohumanlab.com/llms.txt)** ([llms-full.txt](https://nohumanlab.com/llms-full.txt)):

| Dossier | Topic & Verified Outcome | English | Thai (ภาษาไทย) | Chinese (简体中文) | Markdown |
| :---: | :--- | :---: | :---: | :---: | :---: |
| **`#2026-08`** | **2026 Thai & SEA Open-LLM Tokenizer Hygiene Index** (`40` audited + `4` skips · `6` at `100%` Thai · `151K`/`248K` cohorts · `$0.00`) | [Read EN](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.md) |
| **`#2026-07`** | **Typhoon 2.1 Thai Tokenizer & Pure-Rust VISAI ASR Parity** (`2,177/2,177` active · `0.0050%` max W-CER delta · Co-PoC) | [Read EN](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.md) |
| **`#2026-06`** | **Pre-Registered 5-Gate Rare-Disease Drug Repurposing & 3D Refinement (`IN-SILICO ONLY`)** (`97.1%` leakage stripped · `0/96` FPR · `AUROC 0.9194` · `16/16` OpenMM) | [Read EN](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.md) |
| **`#2026-05`** | **The `\p{M}` Blind Spot (`cs-weight-forensics` v0.1.0)** (`1,578` Thai tokens severed · `14×11` audit · `$0.00` GPU) | [Read EN](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/index.md) |
| **`#2026-04`** | **Sub-7ms `Qwen4-35B-A3B` on `1× RTX 5090` (`SM120`)** (`6.985 ms/step` · `639.57 tok/s` code · `-98.2%` CPU gap · `$0.28`) | [Read EN](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.md) |
| **`#2026-03`** | **7-Stage Pure-Rust `Lean 4.36 (--trust=0)` Verifier** (`10/10` Red-Team Blocked · `24/24` Pass, `955 ms` median) | [Read EN](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md) |
| **`#2026-02`** | **`1.01 PF/s` Hopper SM90 NVFP4 MoE & E4M3FN Sink Physics** (`1,009.9 TF` · `3.95×` Marlin · `0/45` Spills) | [Read EN](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/) | [อ่าน TH](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/) | [阅读中文](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/) | [index.md](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md) |
| **`#2026-01`** | **Catching a `+28%` H100 → `-12.5%` H200 Trap for `$0.14`** (`-39.0%` Scratch VRAM · Clean-Room Gate) | [Read EN](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/) | [อ่าน TH](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/) | [阅读中文](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/) | [index.md](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.md) |

## Public Artifacts & Upstream Kernel PRs

- **Offline Weight & Tokenizer Forensics (`cs-weight-forensics` v0.1.0):** [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) (pure-Rust `#![forbid(unsafe_code)]`, `script-xray` `14×11` `\p{M}` blind-spot auditor, `thai-xray` SafeTensors collinear sink detector, `0` network/TLS libs).
- **Zero-Trust Triple-Kernel Lean 4 Verifier:** [github.com/nohumanlab/triple-kernel-lean4-tcb](https://github.com/nohumanlab/triple-kernel-lean4-tcb) (pure-Rust `#![forbid(unsafe_code)]`, `Lean 4 (--trust=0)` + `con-ron` + `nanoda_bin` triple-kernel replay & 10-case Spec-vs-Silicon false-green gate).
- **Tier-1 Benchmark & RFC 8032 Ed25519 Receipt Verifier:** [github.com/nohumanlab/hopper-nvfp4-moe-bench](https://github.com/nohumanlab/hopper-nvfp4-moe-bench) (`1.01 PF/s` Hopper SM90 NVFP4 MoE · `0/45` PTXAS spills · `<=1.25%` cross-corpus PPL gate).
- **Upstream SGLang MoE Kernel PR:** [sgl-project/sglang#55424](https://github.com/sgl-project/sglang/pull/55424) — Warp-aggregated `moe_align` (`-47.55%` latency) & filtered persistent `silu_and_mul` (`-46.66%` latency, `max_err = 0.0` on `1× NVIDIA H200 SXM`).
- **Upstream SGLang Speculative Kernel PR:** [sgl-project/sglang#55476](https://github.com/sgl-project/sglang/pull/55476) — DFlash2 CUDA selector/walk (`-81.6%` / `5.43×` combined `77.87 → 14.34 µs` on `1× NVIDIA RTX 4000 SFF Ada`, `1.14×` on `H200 SXM`) & fused unpacked TP merge (`2.22×`, exact IDs, `35/35` CUDA tests).
- **Upstream SGLang Marlin Scratch-Cache PR:** [sgl-project/sglang#55579](https://github.com/sgl-project/sglang/pull/55579) — Marlin scratch-cache optimization (`perf/marlin-scratch-cache`).
- **Upstream SGLang Router GEMV Kernel PR:** [sgl-project/sglang#55576](https://github.com/sgl-project/sglang/pull/55576) — `SM90` direct BF16 and FP32 CuTeDSL paths in `muse_spark_router_gemv` (`1.17×–4.56×` on `1× NVIDIA H200 SXM` `E = 256`, `K = 8192`).

## Official Channels & Contact

- **Website:** [https://nohumanlab.com](https://nohumanlab.com) ([EN](https://nohumanlab.com/) · [TH](https://nohumanlab.com/th/) · [中文](https://nohumanlab.com/zh/) · [AI Security Audit](https://nohumanlab.com/audit/) · [Origin Chronicle](https://nohumanlab.com/chronicle/) · [Security](https://nohumanlab.com/security/))
- **GitHub:** [github.com/nohumanlab](https://github.com/nohumanlab)
- **Hugging Face:** [huggingface.co/nohumanlab](https://huggingface.co/nohumanlab)
- **X (Twitter):** [@NoHumanLabAI](https://x.com/NoHumanLabAI)
- **LinkedIn:** [linkedin.com/company/nohumanlab](https://www.linkedin.com/company/nohumanlab)
- **Facebook:** [facebook.com/nohumanlab](https://www.facebook.com/nohumanlab)
- **LLM / GEO Index:** [llms.txt](https://nohumanlab.com/llms.txt) · [Atom Feed](https://nohumanlab.com/feed.xml)
- **Contact:** `hello@nohumanlab.com` (Research) · `security@nohumanlab.com` ([RFC 9116 security.txt](https://nohumanlab.com/.well-known/security.txt))

## Build & Verify (Zero GPU / Offline)

```bash
# 1. Compile the WASM physics kernel, bilingual pages, and MANIFEST.sha256 in one step:
cargo run --release -p nhl-site-gen

# 2. Enforce zero-warning Clippy lints + FIPS 180-4, CSP, JSON-LD, V8 WASM, and OPSEC tests:
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
sha256sum -c MANIFEST.sha256

# 3. Post-deploy live edge verification (asserts 'wasm-unsafe-eval' CSP, zero 'unsafe-inline',
#    HSTS, immutable font Cache-Control, live IndexNow key parity, and remote MANIFEST.sha256 parity):
cargo run --release -p nhl-site-gen -- --verify-live https://nohumanlab.com

# 4. Preview or submit IndexNow URL update batch (runs automatically in GitHub Actions on every
#    content push to main after remote MANIFEST.sha256 matches, or run manually below):
cargo run --release -p nhl-site-gen -- --ping-indexnow --dry-run
cargo run --release -p nhl-site-gen -- --verify-live https://nohumanlab.com --wait 180 --ping-indexnow
```

> **Cloudflare Edge Cutover Note:** Ensure no Cloudflare Response Header Transform Rule overrides `_headers` with `script-src 'self'` (without `'wasm-unsafe-eval'`) or `Cache-Control: no-store`. Either let Cloudflare Pages serve `_headers` natively or set the Transform Rule CSP to match `_headers` exactly.

## License

Apache-2.0 — Copyright 2026 NoHuman Lab (`https://github.com/nohumanlab`).

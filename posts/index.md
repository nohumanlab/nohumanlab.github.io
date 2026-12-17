# Research Dossiers & Empirical Postmortems | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/posts/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/
- **Alternate Languages:** https://nohumanlab.com/th/posts/ (th) · https://nohumanlab.com/zh/posts/ (zh-Hans)
- **Updated:** 2026-12-17

> Hardware-grounded GPU kernel monographs, split-trust failure postmortems, and formal verification studies from NoHuman Lab.

## Published Dossiers (8)

### #2026-08 · 2026 Thai & Southeast Asian Open-LLM Tokenizer Hygiene Index (40 Pinned Models, $0.00 GPU) (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/
- **Summary:** Zero-GPU CPU audit across 40 pinned HF models (+4 honest skips): only 6 reach 100.00% Thai (Typhoon-2.1, Gemma/Nemotron-SEA-LION-v3/v4/v5, SeaLLM-v2.5), while 10 Thai models clone Qwen3-4B (aeb13307, 61.42% locked) and 5×248K models lock 64.31% Thai + 48.30% Myanmar.

### #2026-07 · Typhoon 2.1 Thai Tokenizer Hygiene, Deterministic VISAI ASR Parity, and Scoped Thai AI Verification (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/
- **Summary:** Audits scb10x/typhoon2.1-gemma3-4b (2,177/2,177 active Thai tokens, 0 dead sinks, 0.00% unreachable across 10 scripts vs Qwen \p{M} severance), deterministic Pure-Rust VISAI Thai ASR parity (40 models, 0.0050% max W-CER delta in ~0.58 s), and 4 clean-room Co-PoC tracks.

### #2026-06 · Pre-Registered 5-Gate Rare-Disease Drug Repurposing and 3D Structural Refinement (IN-SILICO ONLY) (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/
- **Summary:** Pure-Rust 5-gate discovery strips 97.1% OpenTargets leakage (25,694/26,461), contracts decoy medians 2.4x (0/96 FPR, q_BH=0.0016), and pairs 0.9194 AUROC 3D docking ($0.0526) + 16/16 OpenMM ($0.00) with mandatory PED 8.4 safety gates.

### #2026-05 · The \p{M} Blind Spot: How One Missing Unicode Class Silences 61% of Thai Tokens in Open-Weight LLMs (2026-12-16)

- **HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/
- **Markdown:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/
- **Summary:** Zero-GPU Pure-Rust audit across 14 open-weight tokenizers × 11 scripts and 5 SafeTensors checkpoints: pre_tokenizer.Split omits \p{M}, severing 1,578 Thai tokens (61.38%) 1:1 with dead-sink rows (cos >= 0.985), plus WeightSeal Tier A1 (0.0 active logit diff).

### #2026-04 · Sub-7ms Speculative Decoding for Qwen4-35B-A3B on a Single RTX 5090: Silicon Dissection & v17–v19 Roadmap (2026-12-14)

- **HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/
- **Markdown:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/
- **Summary:** Same-GPU paired A/B cuts step wall to 6.985 ms/step (1.314×, 639.57 tok/s agentic code, -754 to -926 MiB VRAM) by eliminating a 676 µs FlashInfer CPU planning gap (-98.2% across 4 hosts), plus H200 NO_GO lessons and CUPTI v17–v19 roadmap.

### #2026-03 · Stopping Lean 4 Proof Hacking: Inside Our 7-Stage Pure-Rust --trust=0 Verifier (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/
- **Summary:** Why Lean exit code 0 is not a proof, how 7 fail-closed stages (O_NOFOLLOW, lexer, i128 falsifier, prlimit, 128-bit nonce harness, --trust=0) block 10/10 exploits, and 24/24 live telemetry.

### #2026-02 · Breaking 1.01 PF/s on Hopper SM90 NVFP4 MoE — and Fixing E4M3FN Massive-Activation Crushing (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/
- **Summary:** Why Hopper's FP8 WGMMA breaks past H200's 989.4 TF BF16 ceiling (3.95× Marlin, 0/45 spills), why per-token W4A8 drifts +1.481% PPL under 8192× sinks, and how bounded sub-row scaling passes <=1.25% cross-corpus PPL.

### #2026-01 · How Our Outcome Gate Caught a +28% H100 → -12.5% H200 Trap for $0.14 (2026-11-24)

- **HTML:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/
- **Markdown:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/index.md
- **Thai (TH):** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/
- **Simplified Chinese (ZH):** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/
- **Summary:** Empirical postmortem of Bounded RSI: cuobjdump resource forensics, -39% graph-pool VRAM recovery, and why target-silicon gates prevent silent regressions.


<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/ (th) · https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# Typhoon 2.1 Thai Tokenizer Hygiene, Deterministic VISAI ASR Parity, and Scoped Thai AI Verification

**By NoHuman Lab** · December 17, 2026 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*Deploying Thai language and speech systems into regulated enterprise workflows fails silently when upstream checkpoints carry severed combining-mark vocabularies or when ASR benchmarks drift across Python normalization scripts. Extending the cross-script discovery in [Dossier #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/), this monograph audits **`scb10x/typhoon2.1-gemma3-4b`** end-to-end (`2,177 / 2,177` active Thai tokens, `0` dead sinks, `0.00%` unreachable across `10` scripts), pairs those tokenizer gates with a deterministic **Pure-Rust (`std`-only) Thai ASR evaluator** aligned to the **`40`-model, `3,220`-hypothesis VISAI × Paxa Labs Leaderboard (`2026-12-01`)** (`0.0050%` max W-CER delta in `~0.58 s` from a `678 KB` binary), and defines four clean-room **Scoped Co-PoC** tracks under [`/#collaborate`](https://nohumanlab.com/#collaborate).*

> **Verification & Non-Hot-Patch Gate (`$0.00` CPU Pre-Ingest):** Never hot-patch `\p{M}` into an already-trained checkpoint's `tokenizer.json` without retraining — restoring severed multi-mark merges immediately routes live inference into collapsed `cos >= 0.985` dead-sink embedding rows. Enforce tokenizer reachability and `.safetensors` hygiene prior to training, and enforce `flags = []` zero-test-overlap discipline on every speech evaluation.

---

## 1. Typhoon 2.1 Thai Tokenizer & Weight Hygiene (`scb10x/typhoon2.1-gemma3-4b`)

Auditing pinned revision `449413dcc824` (`tokenizer.json` SHA-256 prefix `a872e3bb510a751b`, `7.76 GB` across `3.88B` parameters) with [`cs-weight-forensics`](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`, `O_NOFOLLOW | O_NONBLOCK`, `<= 16 MiB` tensor slab streaming) isolates why `Typhoon 2.1` avoids the combining-mark collapse affecting competing regional checkpoints:

- **SentencePiece Metaspace Integrity:** Across `262,145` vocabulary rows and `514,906` `pair_array` merge rules, **all `2,177 / 2,177` (`100.00%`) Thai tokens are directly reachable and active** in weight space (`0` `UnreachablePreTokenizerSplit`, `0` `IncompleteUtf8`, and `0` `cos >= 0.985` collinear dead sinks).
- **Zero Non-Latin Blind Spots Across `10` Scripts:** Unlike BPE pipelines that sever multi-mark graphemes or emit broken UTF-8 byte fragments in Southeast Asian scripts, `Typhoon 2.1` registers **`0.00%` unreachable tokens across all `10` non-Latin and CJK script sets** audited.
- **Canonical Thai Fertility:** On the `60`-character canonical Thai benchmark sentence, `Typhoon 2.1` emits **`15` tokens (`1.07` tokens/word)**, encoding high-frequency words intact (`"ที่"` -> `ID 5332`, `"เป็น"` -> `ID 15319`, `"ไม่"` -> `ID 18351`).
- **Pre-Ingest Safety & Peak Memory:** SafeTensors structural and numerical sanity checks complete at **`240.07 MiB` peak host RSS** across `7.76 GB` of weights with **`0` pre-ingest safety anomalies**, `0` pickle hazards, and `0` `NaN`/`Inf` rows.

---

## 2. Comparative `\p{M}` Severance & The Non-Hot-Patch Safety Boundary

Comparing `Typhoon 2.1` against four `151,936`-row Qwen-vocabulary checkpoints (`Qwen2.5-3B-Instruct`, `Qwen3-4B`, `SeaLLMs-v3-1.5B-Chat`, and `DeepSeek-R1-Distill-Qwen-1.5B`) demonstrates how a single missing Unicode class in `pre_tokenizer.Split` locks Thai capacity behind dead embedding rows (full 14-model cross-script derivations in [Dossier #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/)):

| Checkpoint (`.safetensors` Audited) | Tokenizer Regime | Thai Tokens | Active (`cos < 0.985`) | Dead Sink (`cos >= 0.985`) | `\p{M}` Split | Thai Sentence Fertility |
|---|---|---:|---:|---:|---:|---|
| **`scb10x/typhoon2.1-gemma3-4b`** | **SentencePiece Metaspace** | **2,177** | **2,177 (`100.00%`)** | **0** | **0 (`0.00%`)** | **15 tok (`1.07`/word)** |
| `Qwen/Qwen2.5-3B-Instruct` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` sim) |
| `Qwen/Qwen3-4B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` sim) |
| `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `cl100k_blind` (`\p{L}+`) | 2,571 | 986 | 1,585 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` sim) |
| `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 957 | 1,614 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` sim) |

Because Qwen's `cl100k` pre-tokenizer matches `\p{L}+` without `\p{M}` combining marks, `"ที่"` (`U+0E17 U+0E35 U+0E48`), `"เป็น"`, and `"ไม่"` are sliced into base-consonant and floating-mark fragments (`["ท", "ี่"]` -> `[35884, 47171]`) before `model.merges` executes. Even Southeast-Asian post-training (`SeaLLMs-v3-1.5B-Chat`, `1,585` dead sinks) cannot awaken those `1,578` blocked merges because gradients never reach `ID 123828`, `ID 124027`, or `ID 124033`. Counterfactual `--simulate-pm-fix` proves a latent **`-53.85%` fertility compression** (`26 -> 12` tokens, `13 -> 1` pre-tokenizer chunks), yet applying that regex patch directly to trained weights is **unsafe** without retraining — making pre-training `script-xray` audits mandatory.

---

## 3. Deterministic Pure-Rust Thai ASR Evaluation (VISAI 6-Group Parity)

Evaluating Thai speech models reliably requires bit-identical normalization, character alignment, and failure accounting across every test split. To eliminate Python runtime drift and non-deterministic script forks, we built a standalone **Pure-Rust (`std`-only, `#![forbid(unsafe_code)]`) Thai ASR evaluation harness** matching the **VISAI × Paxa Labs Thai ASR Leaderboard** specification:

1. **Canonical 6-Group Weighting & Core Index:** Computes `W-CER` across `close` (`25%`), `tvspeech` (`17.5%`), `gs2` (`17.5%`), `fleurs` (`15%`), `isan` (`15%`), and `far` (`10%`), plus `core = (read + video + meeting) / 3` where `read = 0.5 * (fleurs + isan)`, `video = 0.5 * (tvspeech + gs2)`, and `meeting = close`.
2. **Spoken vs. Written Thai Normalizer:** Applies Unicode NFC normalization, folds `เเ -> แ`, `ํา -> ำ`, and Thai numerals `๐-๙ -> 0-9`, strips orphaned combining marks after whitespace boundaries, canonicalizes `tone + combining_vowel -> combining_vowel + tone`, deduplicates repeated marks, and expands spoken integers and `ๆ` (`maiyamok`) deterministically.
3. **`O(n)` Char-Level Levenshtein SDI & 4 Failure Classifiers:** Tracks exact substitutions, deletions, and insertions across multi-reference utterances and classifies four explicit failure modes: `empty`, `wrong_script` (`ref >= 80%` Thai letters & `hyp < 50%` Thai letters), `runaway` (`hyp > 2 * ref + 10`), and `truncated` (`!empty && ref >= 10 && hyp < ref / 2`).

Validating our compiled **`678 KB` static binary** (`lto="fat"`, `codegen-units=1`, `panic="abort"`) directly against the **`2026-12-01` VISAI snapshot (`40` models, `3,220` hypotheses)** executes the full audit in **`~0.58 s`** with tight numerical parity:

| Parity Dimension (`VISAI 2026-12-01`) | Verified Result | Notes / Scope |
|---|---|---|
| **Reference Normalization Exact Match** | **`50 / 50` (`100.00%`)** | Zero mismatch across all sampled VISAI reference strings |
| **Uncut Hypothesis Normalization Match** | **`3,216 / 3,220` (`99.88%`)** | `3/4` residual diffs stem from JSON display-truncated runaway strings |
| **Edit Distance (`e`) Parity** | **`3,219 / 3,220` (`99.97%`)** | `O(n)` char-level Levenshtein SDI DP exact agreement |
| **Per-Model CER Delta (`40` models)** | **`0.0004%` mean / `0.0154%` max** | Well inside `±0.10%` verification tolerance |
| **Leaderboard `W-CER` / `Core` Max Delta** | **`0.0050%` W-CER / `0.0067%` Core** | Exact agreement across all `40` published models within 2-decimal rounding |

---

## 4. VISAI `2026-12-01` Baselines, Clean-Room `flags = []` & Offline Edge ASR R&D

Inspecting the pinned `2026-12-01` VISAI snapshot exposes the real accuracy gap between closed frontier APIs, open-weight transformers, and ultra-compact edge models — and underscores why **zero-test-overlap (`flags = []`)** reporting is non-negotiable:

| VISAI Rank (`2026-12-01`) | Model | Kind / Params | `W-CER` | `Core` | `Far` | Flags (`Overlap Audit`) |
| :---: | :--- | :--- |---:|---:|---:|---|
| **`#1`** | `microsoft/mai-transcribe-2` | Commercial API | **`13.00%`** | `10.56%` | `39.69%` | `flags = []` (clean zero-shot) |
| **`#14`** | **`typhoon-ai/typhoon-asr-qwen-1.7b-ctx`** | **Open (`1.7B`)** | **`19.32%`** | `15.47%` | `61.85%` | **`flags = []` (best clean open-weight)** |
| **`#22`** | `typhoon-ai/typhoon-whisper-large-v3` | Open (`1.55B`) | `21.40%` | `15.43%` | `84.50%` | `flags = []` (clean zero-shot) |
| **`#23`** | `typhoon-ai/typhoon-asr-edge` | Open (`33M`) | `22.60%` | `17.99%` | `73.77%` | `fleurs-train`, `isan-train`, `lotusdis-train` |

Notice two operational realities directly relevant to Thai AI builders:
- **Clean-Room `flags = []` Discipline:** Among open-weight models, `typhoon-asr-qwen-1.7b-ctx` (`19.32%` W-CER) and `typhoon-whisper-large-v3` (`21.40%` W-CER) hold clean `flags = []` status with zero corpus train-split overlap, whereas `typhoon-asr-edge` (`33M`, `22.60%` W-CER) carries explicit training-split flags across `fleurs`, `isan`, and `lotusdis`. Separating `flags = []` baselines from in-domain checkpoints prevents overstated zero-shot claims.
- **Active Offline Edge Thai ASR R&D (Pure Rust):** Using this deterministic VISAI evaluator as an incorruptible external gate, NoHuman Lab is actively researching compact, pure-Rust offline Edge Thai ASR architectures targeting low-latency CPU deployment (`flags = []` zero-overlap discipline, Isan dialect marker preservation, and code-switch Latin recall).

---

## 5. Scoped Thai AI Co-PoC Tracks (`/#collaborate`)

For Thai foundation-model teams, enterprise AI labs, and regulated financial institutions seeking reproducible engineering verification without enterprise bloat, our [`/#collaborate`](https://nohumanlab.com/#collaborate) scope maps directly onto four focused tracks:

1. **Model Supply-Chain Hygiene & Thai Eval (`01 // MODEL HYGIENE & THAI EVAL`):** Offline Pure-Rust pre-ingest `.safetensors` safety gating (`240.07 MiB` RSS on `Typhoon 2.1`), `\p{M}` tokenizer reachability audits, and deterministic 6-group Thai ASR benchmarking (`<= 0.0050%` W-CER delta).
2. **Zero-Trust Agent Verification & Red-Team Audits (`02 // ZERO-TRUST & RED-TEAM`):** Fail-closed `Lean 4 (--trust=0)` verification harnesses (`github.com/nohumanlab/triple-kernel-lean4-tcb`) preventing false-green agentic PoC claims.
3. **GPU Serving, MoE Kernels & Compute Grants (`03 // SILICON & COMPUTE`):** Bare-metal Hopper (`SM90`) / Blackwell (`SM120`) inference optimization (`github.com/nohumanlab/hopper-nvfp4-moe-bench`, upstream SGLang PRs `#55424`, `#55476`, `#55576`, `#55579`) and PTXAS zero-spill auditing.
4. **Scoped 2–4 Week Clean-Room Co-PoCs (`04 // SCOPED CO-POC`):** Three-step execution (`01 Align` 15–20 min intro + 1-page scope -> `02 Baseline` strictly on **public open-weight models or synthetic fixtures** with **zero customer PII and zero production credentials** -> `03 Verify & Handoff` standalone Pure-Rust tooling + deterministic `SHA256SUMS` receipt).

Built under our intentional **`1 · 6 · 1`** solo-principal topology (`1` human principal, `6` specialized Digital Minds, `1` Split-Trust Reality Engine — zero staff augmentation, agency contracting, or `24×7` enterprise SLAs). Reach out via `hello@nohumanlab.com` (`security@nohumanlab.com` per RFC 9116).

---

*Built at **NoHuman Lab** (`1 · 6 · 1` Architecture — Bangkok, Thailand) · [github.com/nohumanlab](https://github.com/nohumanlab) · [`/#collaborate`](https://nohumanlab.com/#collaborate) · `hello@nohumanlab.com` · Browse [All Research Dossiers](https://nohumanlab.com/posts/).*

## How to Cite (NHL-TR-2026-07)

```bibtex
@techreport{nohumanlab2026typhoon_thai_ai,
  author      = {{NoHuman Lab}},
  title       = {{Typhoon 2.1 Thai Tokenizer Hygiene, Deterministic VISAI ASR Parity, and Scoped Thai AI Verification}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-07},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/}
}
```

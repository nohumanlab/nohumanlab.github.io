<!-- Canonical: https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/ | Language: en | Updated: 2026-12-16 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/ (th) · https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/ (zh-Hans)
- **Published:** 2026-12-16
- **Updated:** 2026-12-16

# The `\p{M}` Blind Spot: How One Missing Unicode Class Silences 61% of Thai Tokens in Open-Weight LLMs

**By NoHuman Lab** · December 16, 2026 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*When an open-weight language model carries `1,579` dead Thai embedding rows clustered along a single untrained tail vector (`cos >= 0.985`) — leaving only `992` active out of `2,571` Thai entries — the standard assumption is training-corpus scarcity. Even Southeast-Asian post-trained checkpoints such as `SeaLLMs-v3-1.5B-Chat` (`1,585` dead Thai rows) and `DeepSeek-R1-Distill-Qwen-1.5B` (`1,614` dead rows) fail to wake those embeddings up. Auditing **14 pinned open-weight tokenizers** across **11 Unicode script sets** (`$0.00` GPU spend) in Pure Rust (`cs-weight-forensics script-xray`, `#![forbid(unsafe_code)]`) and joining against **5 Thai-audited SafeTensors checkpoints** within an **8-model (`24.42B` parameters, `48.85 GB`, `< 300 MiB` Peak RSS)** weight-space study isolates the exact structural cause: a single missing Unicode combining-mark class (`\p{M}`) inside `pre_tokenizer.Split`.*

---

## 1. Root Mechanism Inside `tokenizer.json`

Every single one of the `2,571` Thai entries in the `151,936`-row Qwen family (`Qwen2.5-3B-Instruct`, `Qwen3-4B`, `SeaLLMs-v3-1.5B-Chat`, and `DeepSeek-R1-Distill-Qwen-1.5B`) possesses a complete, valid Byte-Pair Encoding (BPE) derivation in `model.merges` (`151,387` merge rules; `151,643` core vocab entries). Rank `123,572` literally defines `"ท" + "ี่" -> "ที่"` (`ID 123828`).

Yet the shipped `pre_tokenizer.Split` regular expression uses GPT-style `cl100k` syntax:

```text
(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*|\s*[\r\n]+|\s+(?!\S)|\s+
```

Notice `\p{L}+` **without** `\p{M}` (`Nonspacing_Mark`, `Spacing_Mark`, `Enclosing_Mark`). In NFC English text, `\p{M}` rarely appears. In Thai, Lao, Khmer, Myanmar, Devanagari, Bengali, Tamil, vocalized Arabic, and NFD Vietnamese, every above/below vowel sign, tone mark, virama, or harakat belongs to `\p{M}`:

- `"ที่"` (`U+0E17 U+0E35 U+0E48`) is cut into `["ท", "ี่"]` -> emitted tokens `[35884, 47171]` instead of `ID 123828`.
- `"เป็น"` is cut into `["เป", "็น"]` -> `[123900, 123909]` instead of `ID 124027`.
- `"ไม่"` is cut into `["ไม", "่"]` -> `[86032, 18625]` instead of `ID 124033`.

Because BPE merges never cross pre-tokenizer chunk boundaries, **`1,578` multi-mark Thai tokens (`61.38%`) — plus `1` incomplete UTF-8 entry (`ID 139793`) totaling `1,579` (`61.42%`) — are mathematically unreachable**. The same regex severs `75/3,635` vocalized Arabic entries (`2.09%` total unreachable including `1` additional partial UTF-8 entry and `2` shadowing/rule misses), `1` CJK variation-selector entry (`ID 119349`, `U+73CA U+E0101`), and `1` Devanagari / `1` Bengali NFC-decomposed entry (`ID 149312`, `ID 149527`).

---

## 2. Pure-Rust Methodology (`script-xray` & `--simulate-pm-fix`)

`cs-weight-forensics` (`Apache-2.0` community core + `WeightSeal Enterprise` air-gapped sanitizer) runs completely offline on CPU (`0` network or TLS libraries linked, `O_NOFOLLOW | O_NONBLOCK` file opens, bounded `<= 16 MiB` tensor slabs achieving `82.70%–98.51%` I/O skip).

For each pinned `tokenizer.json`, `script-xray` parses `normalizer` (Unicode 15.0 NFC and string replacements), `pre_tokenizer` (`Split`, `ByteLevel`, `Digits`, `Metaspace`), `model.vocab`, ordered `model.merges` (supporting both `"a b"` `legacy_string` and `["a", "b"]` `pair_array`), `ignore_merges`, `byte_fallback`, and `decoder`. Every non-special token is classified into five disjoint reachability states:

1. `DirectlyReachable`: Normalizing, pre-tokenizing, and running greedy BPE on the token's UTF-8 string emits `[token_id]` (or mid-word metaspace equivalence holds).
2. `UnreachablePreTokenizerSplit`: Pre-tokenization cuts the token string into `k > 1` chunks before BPE merges run.
3. `UnreachableMergeShadowed`: A single chunk fails to emit `[token_id]` because a lower-rank merge wins first.
4. `UnreachableNoMergeRule`: No valid BPE derivation tree produces the token.
5. `UnreachableIncompleteUtf8`: Raw token bytes do not form valid UTF-8.

Counterfactual `--simulate-pm-fix` expands `\p{L}` to `[\p{L}\p{M}]` (while excluding `\p{M}` from trailing punctuation catch-all terms) and holds `model.vocab` and `model.merges` constant across 12 deterministic fertility benchmark sentences (8 combining-mark scripts, NFC vs. NFD Vietnamese, plus CJK and Latin ASCII negative controls).

---

## 3. Five Tokenizer Lineages Across 14 Models

Auditing 14 pinned HuggingFace `tokenizer.json` releases reveals five distinct structural regimes:

| Model | Lineage Class | Vocab | Thai Split / Tot (Unr.) | Arabic Split / Tot | Thai Fertility | Arabic Fertility | VN NFD Chunks |
|---|---|---:|---:|---:|---:|---:|---|
| `Qwen2.5-3B-Instruct` | `cl100k_blind_vocab` | 151,665 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `Qwen3-4B` | `cl100k_blind_vocab` | 151,669 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `SeaLLMs-v3-1.5B-Chat` | `cl100k_blind_vocab` | 151,646 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `DeepSeek-R1-Distill-1.5B` | `cl100k_blind_vocab` | 151,665 | 1,578 / 2,571 (1,579) | 75 / 3,635 | 26 -> 12 (-53.85%) | 80 -> 62 (-22.50%) | 15 -> 15 (NFC) |
| `Llama-3.1-8B-Instruct` | `cl100k_blind_native` | 128,256 | 0 / 1,394 (3) | 0 / 3,787 | 24 -> 24 (0.0%) | 59 -> 59 (0.0%) | 33 -> 15 |
| `OLMo-2-0425-1B` | `cl100k_blind_native` | 100,278 | 0 / 58 (0) | 0 / 104 | 59 -> 59 (0.0%) | 83 -> 83 (0.0%) | 33 -> 15 |
| `GPT-2` | `gpt2_blind_sparse` | 50,257 | 0 / 0 (0) | 0 / 22 | 120 -> 120 (0.0%) | 109 -> 109 (0.0%) | 37 -> 15 |
| `OLMoE-1B-7B-0924` | `gpt2_blind_sparse` | 50,281 | 0 / 30 (2) | 0 / 92 | 64 -> 64 (0.0%) | 111 -> 111 (0.0%) | 15 -> 15 (NFC) |
| `SmolLM2-1.7B-Instruct` | `gpt2_blind_sparse` | 49,152 | 0 / 2 (0) | 0 / 32 | 116 -> 116 (0.0%) | 94 -> 94 (0.0%) | 37 -> 15 |
| `gpt-oss-20B` (`o200k`) | `o200k_pm_aware` | 200,019 | 0 / 1,561 (16) | 0 / 8,044 | 18 (native) | 63 (native) | 15 (native) |
| `Mistral-Nemo-2407` | `o200k_pm_aware` | 131,072 | 0 / 567 (4) | 0 / 9,444 | 25 (native) | 53 (native) | 15 (native) |
| `DeepSeek-V3` | `deepseek_v3_pm_aware` | 128,815 | 0 / 1,267 (20) | 0 / 3,190 | 17 (native) | 58 (native) | 15 (native) |
| `Typhoon-2.1-Gemma3-4B` | `sp_metaspace` | 262,145 | 0 / 2,177 (0) | 0 / 8,300 | 15 (native) | 53 (native) | 1 (native) |
| `Mistral-7B-v0.3` | `sp_metaspace` | 32,768 | 0 / 57 (0) | 0 / 70 | 61 (native) | 88 (native) | 1 (native) |

1. **Mismatched `cl100k_blind` Vocabularies (Qwen Family):** All four Qwen-based models share byte-identical `model.vocab` (`e5777b24...`, `151,643` core entries), `model.merges` (`33ac6214...`, `151,387` rules), and pipeline (`2bf6e8de...`), even though `Qwen3-4B` stores merges as `pair_array` rather than `legacy_string`. Counterfactual `--simulate-pm-fix` recovers **`1,578/1,578` split Thai tokens** (`61.42% -> 0.04%` unreachable) and **`73/75` split Arabic tokens** (`2.09% -> 0.08%`), cutting canonical Thai fertility by **`53.85%`** (`26 -> 12` tokens, chunks `13 -> 1`) and vocalized Arabic fertility by **`22.50%`** (`80 -> 62` tokens, chunks `49 -> 9`), while leaving CJK (`22 -> 22`) and Latin (`14 -> 14`) controls unchanged.
2. **Native-Blind `cl100k` (`Llama-3.1-8B-Instruct`, `OLMo-2-0425-1B`):** Trained directly under `\p{M}`-blind splitting, `Llama-3.1` (`ignore_merges = true`) never learned intact whole Thai words (`exact_vocab_token_id = null` for `"ที่"`, `"เป็น"`, `"ไม่"`). Instead, its merges absorb cross-boundary artifacts gluing trailing marks onto the next consonant (`"็นท"`, `"่ได"`, `"้ม"`) or onto Devanagari danda punctuation (`U+0948 U+0902 U+0964`, `ID 101130`), causing `--simulate-pm-fix` to bump Devanagari tokens `27 -> 28` (`-3.70%`) when `U+0964` detaches. Without `NFC` normalization, NFD Vietnamese shatters from `15` chunks into `33` chunks (`18 -> 52` tokens on `Llama-3.1`; `36 -> 66` on `OLMo-2`).
3. **Legacy `GPT-2` Blind (`GPT-2`, `OLMoE-1B-7B-0924`, `SmolLM2-1.7B`):** With `0–30` Thai tokens, Thai collapses to `64–120` tokens on the 60-character benchmark sentence and Myanmar collapses to `186` tokens (`3.00` tokens/char).
4. **Modern `\p{M}`-Aware Regex (`gpt-oss-20B`, `Mistral-Nemo-2407`, `DeepSeek-V3`):** `0` `PreTokenizerSplit` across all 11 scripts, yet multi-byte BPE merges still produce `IncompleteUtf8` fragments — most visibly **`107/234` (`45.73%`)** Myanmar entries in `Mistral-Nemo-2407` and **`33/61` (`54.10%`)** in `DeepSeek-V3`.
5. **SentencePiece Metaspace (`Typhoon-2.1-Gemma3-4B`, `Mistral-7B-v0.3`):** Zero regex `\p{M}` splitting and zero incomplete UTF-8 fragments; `Typhoon-2.1-Gemma3-4B` reaches **`0.00%` unreachable across all 10 non-Latin and CJK scripts** (`2,177/2,177` active Thai tokens) and the lowest sentence fertility (`15` Thai, `12` Devanagari, `10` Bengali).

---

## 4. Joint `2x2` Weight-Space Proof (5 SafeTensors Checkpoints)

To verify whether tokenizer unreachability maps directly to dead embedding vectors, we join `script-xray` with `thai-xray` SafeTensors row-norm and collinearity (`cos >= 0.985`) scans across the **5 Thai-audited checkpoints** (weight-space dead-sink claims apply strictly to these 5 scanned `.safetensors` checkpoints; the other 9 models were audited via `tokenizer.json` only):

| Checkpoint | Total Thai | Active (`cos < 0.985`) | Dead Sink (`cos >= 0.985`) | Reachable & Active | Reachable & Dead |
|---|---:|---:|---:|---:|---:|
| `Typhoon-2.1-Gemma3-4B` | 2,177 | 2,177 | 0 | 2,177 | 0 |
| `Qwen2.5-3B-Instruct` | 2,571 | 992 | 1,579 | 992 | 0 |
| `Qwen3-4B` | 2,571 | 992 | 1,579 | 992 | 0 |
| `SeaLLMs-v3-1.5B-Chat` | 2,571 | 986 | 1,585 | 986 | >= 6 |
| `DeepSeek-R1-Distill-Qwen-1.5B` | 2,571 | 957 | 1,614 | 957 | >= 35 |

In `Qwen2.5-3B` and `Qwen3-4B`, the `992` directly reachable Thai tokens (`60/60` below `ID 123828` and `932/2,511` at `ID >= 123828`) match the `992` active rows `1:1`, and the `1,578` regex-split + `1` partial UTF-8 tokens match the `1,579` collapsed dead-sink rows (`L2` norm `0.405` and `0.365` vs. reference `1.115` and `1.128`) `1:1`. By the pigeonhole principle, because at most `1,579` Thai entries are unreachable under `tokenizer.json`, `SeaLLMs-v3` (`1,585` dead) and `DeepSeek-R1-Distill` (`1,614` dead) contain at least **`6`** and **`35`** *Reachable-but-Untrained* dead rows — proving that Southeast-Asian fine-tuning did not revive the `\p{M}`-severed rows because `pre_tokenizer.Split` blocked gradient updates to them.

---

## 5. Mandatory Safety Warning & Post-Training Remediation (`WeightSeal`)

> **UNSAFE TO HOT-PATCH TRAINED WEIGHTS:** Do not edit `tokenizer.json` to add `\p{M}` onto an already-trained checkpoint without retraining. Restoring whole-word chunks immediately routes live inference straight into collapsed dead-sink embedding and output-head rows (`ID 123828` `"ที่"`, `ID 124027` `"เป็น"`, `ID 124033` `"ไม่"`, `cos >= 0.985`) that never received gradient updates.

Deploy the toolkit in two distinct lifecycle gates:

1. **Pre-Training Gate (`cs-weight-forensics script-xray`, Open-Core `Apache-2.0`):** Audit `tokenizer.json` across all target scripts before spending GPU budget so `\p{M}` omissions and `IncompleteUtf8` fragments are fixed before training begins.
2. **Post-Training Hygiene & VRAM Optimization (`WeightSeal Enterprise` + `moe-audit`):** Validated across an **8-model (`24.42B` parameters, `48.85 GB`, `43.50–299.67 MiB` Peak RSS)** SafeTensors cohort:
   - **Pre-Ingest Safety (`audit-safety`):** Flags MLP/attention row-norm spikes up to `111.94x` (`Qwen2.5-3B`) and `52.00x` (`OLMoE-1B-7B`) with zero pickle or `NaN` false-negatives.
   - **`WeightSeal Tier A1` (`OLMo-2-0425-1B`, `2.97 GB`):** Dual-Witness partitioning flagged `29` candidate rows, scrubbed **`18`** confirmed dead rows via `ChaCha20`, preserved **`11`** ambiguous rows in the active subspace, and certified **`0.0` active logit diff**, softmax **`KL = 3.235e-12`**, and **`10,000 bps` top-1 agreement** under an offline Hybrid **`Ed25519 + ML-DSA-65`** (`FIPS 204`) `SanitizerCertV1` receipt.
   - **Offline MoE Tiering (`moe-audit`, `OLMoE-1B-7B-0924`):** Partitions `1,024` experts (`12.88 GB`) into `46` hot HBM experts (`578.81 MB`) and `978` host-RAM warm experts — a **`95.50%` (`9,550 bps`) VRAM tiering reduction** measured at `299.67 MiB` host RSS.

For air-gapped enclave licensing or scoped 2–4 week clean-room evaluations (`NoHuman Lab` `1 · 6 · 1` architecture), contact `hello@nohumanlab.com` (`security@nohumanlab.com` for security disclosures).

---

## 6. Reproducible CLI Commands & Release `v0.1.0` Provenance

Verify locally with `$0.00` GPU spend using the open-source Pure-Rust release (`https://github.com/nohumanlab/cs-weight-forensics`, monorepo pin `49e8ef778ec6d72aa8c58e065d30a978d725cab5`):

```bash
# Audit any pinned tokenizer.json across all 11 Unicode script sets with counterfactual \p{M} simulation
cs-weight-forensics --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"

# Deterministically regenerate the Pure-Rust SVG figures from paper/raw-cross-script-results.json
cargo run --offline -p cs-wf-ctscan --example render_paper_figures -- \
  --input paper/raw-cross-script-results.json --out-dir paper/figures
```

| Release `v0.1.0` Artifact | SHA-256 Digest | Scope / Notes |
|---|---|---|
| `cs-weight-forensics-community-v0.1.0.tar` | `dce12b3961387429c45252f7409c5b8fa3fdc79cdce9f7c00e9ac9705a3172c0` | Apache-2.0 clean-room source (`40/40` tests, `0` leaks) |
| `arxiv-submission-v0.1.0.tar` | `0b3e3c329fc195d7ec69bcf080f747427a5d4fbafcbcaa288ba4c575653b7697` | Pure-ASCII `pdflatex` 2-column LaTeX bundle |
| `The_pM_Blind_Spot_CS_WeightForensics_2026.pdf` | `7bbb67ac448cb7bf764a8ddd501092c750b49b3defdaefd68605791180e39cb5` | Compiled Typst preprint (`283,178` bytes) |

---

## 7. Pinned 14-Model HuggingFace Revisions

| Slug | HuggingFace Repository | Pinned Commit SHA-1 | `tokenizer.json` SHA-256 (16-hex) | Merges |
|---|---|---|---|---:|
| `qwen2.5-3b-instruct` | `Qwen/Qwen2.5-3B-Instruct` | `aa8e72537993` | `c0382117ea329cdf` | 151,387 |
| `qwen3-4b` | `Qwen/Qwen3-4B` | `1cfa9a720891` | `aeb13307a71acd8f` | 151,387 |
| `seallms-v3-1.5b-chat` | `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `560ccd5b2939` | `250cd9ded45fd75c` | 151,387 |
| `deepseek-r1-distill-qwen-1.5b` | `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `ad9f0ae0864d` | `88145e3c3249adc2` | 151,387 |
| `llama-3.1-8b-unsloth` | `unsloth/Meta-Llama-3.1-8B-Instruct` | `a2856192dd7c` | `6b9e4e7fb171f92f` | 280,147 |
| `olmo-2-0425-1b-instruct` | `allenai/OLMo-2-0425-1B-Instruct` | `48d788eca847` | `73fd5254624f39a8` | 100,000 |
| `gpt2` | `openai-community/gpt2` | `607a30d783df` | `8414cab924d8b9b3` | 50,000 |
| `olmoe-1b-7b` | `allenai/OLMoE-1B-7B-0924-Instruct` | `7f1c97f440f0` | `b1fb1517c84c6d51` | 50,009 |
| `smollm2-1.7b-instruct` | `HuggingFaceTB/SmolLM2-1.7B-Instruct` | `31b70e2e869a` | `9ca9acddb6525a19` | 48,900 |
| `gpt-oss-20b` | `openai/gpt-oss-20b` | `6cee5e81ee83` | `0614fe83cadab421` | 446,189 |
| `mistral-nemo-instruct-2407` | `mistralai/Mistral-Nemo-Instruct-2407` | `04d8a90549d2` | `e11c71726323d33d` | 269,443 |
| `deepseek-v3` | `deepseek-ai/DeepSeek-V3` | `e815299b0bcb` | `621ac2e32d0dba65` | 127,741 |
| `typhoon2.1-gemma3-4b` | `scb10x/typhoon2.1-gemma3-4b` | `449413dcc824` | `a872e3bb510a751b` | 514,906 |
| `mistral-7b-v0.3` | `mistralai/Mistral-7B-v0.3` | `caa1feb0e54d` | `e553af6fff7d7ad7` | 58,980 |

---

*Built at **NoHuman Lab** (`1 · 6 · 1` Architecture — Bangkok, Thailand) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · Browse [All Research Dossiers](https://nohumanlab.com/posts/).*

## How to Cite (NHL-TR-2026-05)

```bibtex
@techreport{nohumanlab2026pm_blind_spot,
  author      = {{NoHuman Lab}},
  title       = {{The \textbackslash{}p\{M\} Blind Spot: How One Missing Unicode Class Silences 61\% of Thai Tokens in Open-Weight LLMs}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-05},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/}
}
```

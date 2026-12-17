<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/ (th) · https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/ (zh-Hans)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# 2026 Thai & Southeast Asian Open-LLM Tokenizer Hygiene Index

**By NoHuman Lab** · December 17, 2026 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*Extending the single-model `\p{M}` mechanism in [Dossier #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/) and the Typhoon 2.1 case study in [Dossier #2026-07](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/), this index audits **40 pinned Hugging Face open-LLM repositories** (`19` Thailand, `15` Southeast Asia regional, `6` Global baselines) plus **4 honestly skipped candidates** lacking a root `tokenizer.json` at `$0.00` GPU spend (`0` model weight files downloaded). Running [`cs-weight-forensics script-xray`](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`) across 11 scripts exposes a sharp structural divide: only **6 models achieve 100.00% Thai reachability**, while **20 Thai and SEA models in the `151K` Qwen cohort** lock out **`1,579 / 2,571` (`61.42%`)** Thai tokens, and **5 newer `248K` models** strand **`3,692 / 5,741` (`64.31%`)** Thai tokens alongside severe Myanmar and Khmer losses.*

> **Safety Warning (`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`):** Never hot-patch `\p{M}` into `pre_tokenizer.Split` on an already-trained checkpoint without retraining. Restoring severed merges routes live inference straight into untrained tail-sink embedding rows (`cos >= 0.985`). Enforce `script-xray` as a **pre-training** gate before initializing weights; for already-shipped checkpoints, sanitize dead-sink rows rather than editing `tokenizer.json` in place.

---

## 1. Executive Index Findings & Scope (`40` Audited + `4` Skips)

Every metric in this index was generated offline on CPU (`$0.00` GPU spend, `0` `.safetensors`/`.bin`/`.pt`/`.gguf`/`.onnx` weight downloads) from pinned `tokenizer.json` commits using `cs-weight-forensics --threads 4 --json script-xray <tokenizer.json> --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"`:

1. **Six Thai & SEA Models Achieve 100.00% Thai Reachability (`0` Unreachable Thai Tokens):**
   - `typhoon-ai/typhoon2.1-gemma3-4b` (formerly `scb10x/typhoon2.1-gemma3-4b`, `sentencepiece_metaspace`): **`2,177 / 2,177`** Thai tokens reachable (`0` unreachable across Thai, Lao, Khmer, Myanmar, Vietnamese, Arabic, Devanagari, Bengali, Tamil, and CJK; `15` tokens Thai benchmark fertility).
   - `aisingapore/Gemma-SEA-LION-v4-27B-IT` (`sentencepiece_metaspace`): **`2,177 / 2,177`** Thai tokens reachable (`0` unreachable across all 10 non-Latin/CJK scripts; `15` tokens Thai fertility).
   - `aisingapore/Gemma-SEA-LION-v5-E2B` (`sentencepiece_metaspace`): **`2,177 / 2,177`** Thai tokens reachable (`0` unreachable across Thai, Lao, Khmer, Myanmar, Vietnamese, Arabic, and Devanagari; `15` tokens Thai fertility).
   - `aisingapore/Nemotron-SEA-LION-v5-E4B` (`sentencepiece_metaspace`): **`2,177 / 2,177`** Thai tokens reachable (`0` unreachable across Thai, Lao, Khmer, Myanmar, Vietnamese, Arabic, and Devanagari; `15` tokens Thai fertility).
   - `aisingapore/Gemma-SEA-LION-v3-9B-IT` (`sentencepiece_metaspace`): **`1,287 / 1,287`** Thai tokens reachable (`0` unreachable across all 11 audited scripts; `16` tokens Thai fertility).
   - `SeaLLMs/SeaLLM-7B-v2.5` (`pm_aware_native: true`, Gemma-256k lineage): **`1,287 / 1,287`** Thai tokens reachable (`0` unreachable across all 11 audited scripts; `16` tokens Thai fertility).
2. **The `151K` Qwen Cohort (`20` Thai/SEA Models + `3` Global Baselines):**
   - Ten audited Thai releases ship the **byte-identical `Qwen/Qwen3-4B` `tokenizer.json` (`aeb13307a71acd8f`, `151,669` vocab, `151,387` merges)**: `typhoon-ai/typhoon2.5-qwen3-4b`, `typhoon-ai/typhoon2.5-qwen3-30b-a3b`, `typhoon-ai/typhoon-translate1.5-4b`, `KBTG-Labs/THaLLE-0.2-ThaiLLM-8B-fa`, `KBTG-Labs/ThaiLLM-8B-Instruct`, `ThaiLLM/ThaiLLM-8B`, `ThaiLLM/ThaiLLM-30B`, `nectec/pathumma-thaillm-8b-think-3.0.0`, `nectec/Pathumma-ThaiLLM-qwen3-8b-it-2.0.0`, and `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview`.
   - Joined by `KBTG-Labs/THaLLE-0.1-7B-fa`, `openthaigpt/openthaigpt1.5-7b-instruct`, `openthaigpt/openthaigpt-1.6-72b-instruct`, `openthaigpt/openthaigpt-r1-32b-instruct`, `SeaLLMs/SeaLLMs-v3-7B-Chat`, `SeaLLMs/SeaLLMs-v3-1.5B-Chat`, `sail/Sailor2-1B`, `sail/Sailor2-8B`, `sail/Sailor2-8B-Chat`, `sail/Sailor2-20B`, and three global baselines (`Qwen/Qwen2.5-3B-Instruct`, `Qwen/Qwen3-4B`, `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B`), all 23 leave **`1,579 / 2,571` (`61.42%`)** Thai tokens unreachable (`1,578` split + `1` incomplete UTF-8). Counterfactual `--simulate-pm-fix` recovers **`1,578`** Thai tokens and cuts sentence fertility from **`26 -> 12` tokens (`-53.85%`)**.
3. **The `248K` Cohort (`5` Models) Doubles Stranded Thai Capacity:**
   - `nectec/Pathumma-llm-text-4.0.0`, `nectec/Pathumma-llm-vision-3.0.0-preview`, `aisingapore/Qwen-SEA-LION-v5-9B`, `aisingapore/Qwen-SEA-LION-v5-27B`, and `aisingapore/Qwen-SEA-LION-v5-397B-A17B-Plus` expand Thai vocabularies to `5,741` tokens (`vocab_size` `248,070`–`248,077`), yet **`3,692 / 5,741` (`64.31%`)** remain unreachable (`2,049` reachable) under `cl100k_blind`, alongside **`71 / 147` (`48.30%`)** Myanmar and **`16 / 79` (`20.25%`)** Khmer. Counterfactual `--simulate-pm-fix` recovers **`3,683`** Thai tokens and compresses sentence fertility from **`26 -> 11` tokens (`-57.69%`)**.

---

## 2. Thailand Open-LLM Roster (`19` Audited Models)

All 19 Thailand-focused models below are pinned to exact Hugging Face commit SHAs and audited via `tokenizer.json` SHA-256 digests (`16-hex` prefix shown; full `64-hex` digests preserved in our reproducible index):

| Repository | Pinned Commit (`12-hex`) | `tokenizer.json` (`16-hex`) | Class | Vocab | Thai Reach. / Total | Thai Unreachable | `pm_fix` Recov. | Thai Fert. (`base->fix`) | Trace `"ที่"/"เป็น"/"ไม่"` |
| :--- | :--- | :---: | :--- | ---: | :---: | ---: | ---: | :---: | :---: |
| `typhoon-ai/typhoon2.1-gemma3-4b` *(alias: `scb10x`)* | `449413dcc824` | `a872e3bb510a751b` | `sentencepiece_metaspace` | 262,145 | **2,177 / 2,177** | **0 (0.00%)** | 0 | `15 -> 15` (0.00%) | `1/1/1 -> 1/1/1` |
| `typhoon-ai/typhoon2.5-qwen3-4b` | `ce0a7416fe82` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `typhoon-ai/typhoon2.5-qwen3-30b-a3b` | `8f3c10ed144b` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `typhoon-ai/typhoon-translate1.5-4b` | `c6cc4d395539` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/THaLLE-0.2-ThaiLLM-8B-fa` | `b7ace33a7f09` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/ThaiLLM-8B-Instruct` | `1eda33c1d882` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `KBTG-Labs/THaLLE-0.1-7B-fa` | `b19f85df30c7` | `a12e3ba5d5e0ad17` | `cl100k_blind` | 151,646 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `ThaiLLM/ThaiLLM-8B` | `9eb8c8a111ed` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `ThaiLLM/ThaiLLM-30B` | `a7999e164240` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-llm-text-4.0.0` | `f5c61b71a379` | `06b9509352d2af50` | `cl100k_blind` | 248,077 | 2,049 / 5,741 | 3,692 (64.31%) | 3,683 | `26 -> 11` (-57.69%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-llm-vision-3.0.0-preview` | `6de0132fadad` | `06b9509352d2af50` | `cl100k_blind` | 248,077 | 2,049 / 5,741 | 3,692 (64.31%) | 3,683 | `26 -> 11` (-57.69%) | `2/2/2 -> 1/1/1` |
| `nectec/pathumma-thaillm-8b-think-3.0.0` | `b37ab1d791ad` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-ThaiLLM-qwen3-8b-it-2.0.0` | `73748ec37046` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `nectec/Pathumma-vision-3.1.0` | `6984c0c6384e` | `34f566e728995769` | `gpt2_bytelevel_blind` | 72,505 | 1 / 84 | 83 (98.81%) | 0 | `118 -> 118` (0.00%) | `6/8/6 -> 6/8/6` |
| `openthaigpt/openthaigpt1.5-7b-instruct` | `44d757c03171` | `c0382117ea329cdf` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-1.0.0-7b-chat` | `7412d9790820` | `c3be8672a66edeb9` | `other` *(shadowed)* | 41,075 | 1,400 / 8,299 | 6,899 (83.13%) | 0 | `12 -> 12` (0.00%) | `1/1/1 -> 1/1/1` |
| `openthaigpt/openthaigpt-1.6-72b-instruct` | `9dc3e43e8fae` | `9c5ae00e602b8860` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-r1-32b-instruct` | `3e3512936b3c` | `e20ddafc659ba902` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview` | `7b346b703b7f` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |

Notice the structural clustering inside Thailand's ecosystem: 10 distinct Thai LLM releases across four organizations share the exact `aeb13307a71acd8f` `tokenizer.json` from `Qwen/Qwen3-4B`, while `openthaigpt1.5-7b-instruct` shares `c0382117ea329cdf` with `Qwen/Qwen2.5-3B-Instruct`, and `THaLLE-0.1-7B-fa` shares `a12e3ba5d5e0ad17` with `SeaLLMs/SeaLLMs-v3-7B-Chat`. Only `typhoon2.1-gemma3-4b` avoids `cl100k_blind` severance completely (`0 / 2,177`).

---

## 3. Southeast Asia Regional Roster (`15`) & Global Baselines (`6`)

Comparing `15` Southeast Asian regional models against `6` global baselines highlights how pre-tokenizer architecture drives cross-lingual vocabulary survival even within the same research lab:

| Region & Repository | Pinned Commit (`12-hex`) | `tokenizer.json` (`16-hex`) | Class | Vocab | Thai Unreachable | Myanmar Unreach. | Khmer Unreach. | `pm_fix` Thai Fert. |
| :--- | :--- | :---: | :--- | ---: | :---: | ---: | ---: | :---: |
| SEA · `aisingapore/Gemma-SEA-LION-v3-9B-IT` | `c519e6d7bdb0` | `3f289bc05132635a` | `sentencepiece_metaspace` | 256,000 | **0 / 1,287 (0.00%)** | **0 / 123** | **0 / 88** | `16 -> 16` |
| SEA · `aisingapore/Gemma-SEA-LION-v4-27B-IT` | `81dcc29c4739` | `4667f2089529e8e7` | `sentencepiece_metaspace` | 262,145 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Gemma-SEA-LION-v5-E2B` | `ee54ae354344` | `ab26b2add729e6f6` | `sentencepiece_metaspace` | 262,144 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Nemotron-SEA-LION-v5-E4B` | `2a0c16a59892` | `91d9cf86906f78e1` | `sentencepiece_metaspace` | 262,144 | **0 / 2,177 (0.00%)** | **0 / 507** | **0 / 599** | `15 -> 15` |
| SEA · `aisingapore/Nemotron-SEA-LION-v4.8-30B-A3B` | `a2390696bfde` | `623c34567aebb185` | `o200k_pm_aware` | 131,072 | 4 / 567 (0.71%) | 107 / 234 | 0 / 0 | `25 -> 25` |
| SEA · `aisingapore/Qwen-SEA-LION-v5-9B` | `f34956579aca` | `5f9e4d4901a92b99` | `cl100k_blind` | 248,070 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `aisingapore/Qwen-SEA-LION-v5-27B` | `47cf8c8f3a40` | `0997f410c57a1f4e` | `cl100k_blind` | 248,077 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `aisingapore/Qwen-SEA-LION-v5-397B-A17B-Plus` | `611a0cbea98d` | `5f9e4d4901a92b99` | `cl100k_blind` | 248,070 | 3,692 / 5,741 (64.31%) | 71 / 147 | 16 / 79 | `26 -> 11` (-57.69%) |
| SEA · `SeaLLMs/SeaLLM-7B-v2.5` | `a961daf713dc` | `d0d908b4f9326e09` | `other` (`pm_aware`) | 256,000 | **0 / 1,287 (0.00%)** | **0 / 123** | **0 / 88** | `16 -> 16` |
| SEA · `SeaLLMs/SeaLLMs-v3-7B-Chat` | `a9900348910a` | `a12e3ba5d5e0ad17` | `cl100k_blind` | 151,646 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `560ccd5b2939` | `250cd9ded45fd75c` | `cl100k_blind` | 151,646 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-1B` | `75c2856ffc7e` | `a8506e7111b80c6d` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-8B` | `fb9e3b997bd6` | `22bfef58b74d2fa4` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-8B-Chat` | `577d5b274586` | `82bf42f9364aa867` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| SEA · `sail/Sailor2-20B` | `e83f558c7e38` | `22bfef58b74d2fa4` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `Qwen/Qwen2.5-3B-Instruct` | `aa8e72537993` | `c0382117ea329cdf` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `Qwen/Qwen3-4B` | `1cfa9a720891` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `ad9f0ae0864d` | `88145e3c3249adc2` | `cl100k_blind` | 151,665 | 1,579 / 2,571 (61.42%) | 0 / 37 | 2 / 38 | `26 -> 12` (-53.85%) |
| GLOBAL · `deepseek-ai/DeepSeek-V3` | `e815299b0bcb` | `621ac2e32d0dba65` | `deepseek_v3_pm_aware` | 128,815 | 20 / 1,267 (1.58%) | 33 / 61 | 3 / 18 | `17 -> 17` |
| GLOBAL · `openai/gpt-oss-20b` | `6cee5e81ee83` | `0614fe83cadab421` | `o200k_pm_aware` | 200,019 | 16 / 1,561 (1.02%) | 0 / 295 | 25 / 348 | `18 -> 18` |
| GLOBAL · `unsloth/Meta-Llama-3.1-8B-Instruct` | `a2856192dd7c` | `6b9e4e7fb171f92f` | `cl100k_blind` | 128,256 | 3 / 1,394 (0.22%) | 0 / 0 | 2 / 3 | `24 -> 24` |

Within AI Singapore's v5 cohort alone, **the exact same lab produces both extremes**: `Gemma-SEA-LION-v5-E2B` and `Nemotron-SEA-LION-v5-E4B` preserve SentencePiece Metaspace (`0 / 2,177` Thai, `0 / 507` Myanmar, `0 / 599` Khmer unreachable), whereas `Qwen-SEA-LION-v5-{9B,27B,397B-A17B-Plus}` inherit `cl100k_blind` and lose `64.31%` of Thai (`3,692 / 5,741`), `48.30%` of Myanmar (`71 / 147`), and `20.25%` of Khmer (`16 / 79`). Meanwhile, `Nemotron-SEA-LION-v4.8-30B-A3B` (`o200k_pm_aware`) keeps Thai splitting low (`4 / 567` = `0.71%`) yet carries **`107 / 234` (`45.73%`)** unreachable Myanmar entries (`IncompleteUtf8`).

---

## 4. Cross-Script SEA Audit, Edge Cases & Honest Skips

Beyond `\p{M}` pre-tokenizer splitting, auditing all 40 models surfaces two distinct non-`\p{M}` failure modes plus four candidates excluded for missing a root `tokenizer.json`:

1. **`openthaigpt/openthaigpt-1.0.0-7b-chat` (`unreachable_merge_shadowed`):** With `pm_aware_native: true`, `"ที่"`, `"เป็น"`, and `"ไม่"` still resolve to `1` token each (`12`-token benchmark fertility), yet **`6,899 / 8,299` (`83.13%`)** expanded Thai entries — plus `15 / 15` Myanmar and `6 / 6` Khmer — are shadowed by earlier BPE merge rules and never emitted.
2. **`nectec/Pathumma-vision-3.1.0` (`IncompleteUtf8` byte collapse):** Using `gpt2_bytelevel_blind` (`72,505` vocab), **`83 / 84` (`98.81%`)** Thai tokens, **`158 / 158` (`100.00%`)** Myanmar, and **`110 / 111` (`99.10%`)** Khmer fail UTF-8 boundary checks, collapsing Thai benchmark fertility to **`118` tokens** (`6 / 8 / 6` tokens on `"ที่"` / `"เป็น"` / `"ไม่"`).
3. **`248K` Multi-Script Collateral Loss:** Across all five `248K` `cl100k_blind` models, the same `\p{M}` blind spot strands `2 / 37` Lao (`5.41%`), `264 / 8,816` Arabic (`2.99%`), **`677 / 959` Devanagari (`70.59%`)**, **`319 / 531` Bengali (`60.08%`)**, and **`172 / 268` Tamil (`64.18%`)**.

| Skipped Candidate | Pinned Commit (`12-hex`) | Status | Observed Repository Layout |
| :--- | :--- | :--- | :--- |
| `nectec/Pathumma-llm-text-1.0.0` | `8220e1f3b0ad` | `skipped_no_tokenizer_json` | Legacy `vocab.json` + `merges.txt` + `tokenizer_config.json`; no `tokenizer.json`. |
| `nectec/Pathumma-llm-text-qwen4-35b-a3b-4.1.0` | `7152ee4443b4` | `skipped_no_root_tokenizer_json` | Custom `tiktoken.model` + `tokenization_qwen4.py`; only `tokenizer-compat/tokenizer.json`. |
| `ThaiLLM/ThaiLLM-27B-Prescreen` | `7e97fc3fb579` | `skipped_no_tokenizer_json` | LoRA adapter-only repository (`adapter_config.json` + `adapter_model.safetensors`). |
| `typhoon-ai/khammoon` | `52e6550d3cd4` | `skipped_no_tokenizer_json` | Token-classification repository containing `vocab.json` only; no `tokenizer.json`. |

---

## 5. Constructive Pre-Training Remediation & Non-Hot-Patch Gate

1. **Include `\p{M}` in `pre_tokenizer.Split` before pre-training:** Replace `\p{L}+` with `[\p{L}\p{M}]+` (matching `o200k_pm_aware` and `deepseek_v3_pm_aware` conventions while excluding `\p{M}` from trailing punctuation catch-alls) so combining vowels, tone marks, viramas, and harakats remain attached to their base letters before BPE merges execute.
2. **Preserve SentencePiece Metaspace on Gemma / Nemotron bases:** Keeping SentencePiece Metaspace intact (`typhoon2.1-gemma3-4b`, `Gemma-SEA-LION-v3/v4/v5`, `Nemotron-SEA-LION-v5-E4B`) prevents regex pre-splitting altogether and preserves `100.00%` Thai vocabulary reachability.
3. **Run `cs-weight-forensics script-xray` as a CI gate prior to training:** Catch `\p{M}` severance, `IncompleteUtf8` fragments (`Pathumma-vision-3.1.0`, `Nemotron-v4.8` Myanmar), and `unreachable_merge_shadowed` expansions (`openthaigpt-1.0.0-7b-chat`) before spending GPU compute.
4. **Do NOT hot-patch `tokenizer.json` on shipped weights (`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`):** For already-trained checkpoints, apply WeightSeal Tier A1 hygiene or retrain embeddings alongside the corrected pre-tokenizer instead of editing `tokenizer.json` in place.

---

## 6. Reproducible Offline CLI Provenance (`$0.00` GPU)

Reproduce the complete 40-model audit locally on CPU using the open-source Pure-Rust release at [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) (`#![forbid(unsafe_code)]`, zero network dependencies, zero model weights required):

```bash
cs-weight-forensics --threads 4 --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"
```

---

*Built at **NoHuman Lab** (`1 · 6 · 1` Architecture — Bangkok, Thailand) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · `security@nohumanlab.com` · Browse [All Research Dossiers](https://nohumanlab.com/posts/).*

## How to Cite (NHL-TR-2026-08)

```bibtex
@techreport{nohumanlab2026sea_tokenizer_index,
  author      = {{NoHuman Lab}},
  title       = {{2026 Thai \& Southeast Asian Open-LLM Tokenizer Hygiene Index (40 Pinned Models, \$0.00 GPU)}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-08},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/}
}
```

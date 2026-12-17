<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/ (en) · https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/ (th)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# 2026 泰国与东南亚开源大语言模型分词器健康指数

**作者：NoHuman Lab** · 2026 年 12 月 17 日 · [nohumanlab.com](https://nohumanlab.com/zh/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [English (EN)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/) · [全部研究档案](https://nohumanlab.com/zh/posts/)

*承接 [档案 #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/) 揭示的 `\p{M}` 单字符类缺失机制以及 [档案 #2026-07](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/) 对 Typhoon 2.1 的端到端验证，本指数以 `$0.00` GPU 算力（`0` 模型权重下载）对 **40 个锁定版本的 Hugging Face 开源大模型仓库**（`19` 个泰国模型、`15` 个东南亚区域模型、`6` 个全球基线）以及 **4 个因缺少根目录 `tokenizer.json` 而诚实跳过的候选仓库** 开展离线 Pure-Rust 审计（[`cs-weight-forensics script-xray`](https://github.com/nohumanlab/cs-weight-forensics)，`#![forbid(unsafe_code)]`）。跨 11 种文字系统的测量呈现剧烈分化：仅 **6 款模型实现 100.00% 泰语词元可达**；**`151K` Qwen 队列中的 20 款泰国与东南亚模型** 封死了 **`1,579 / 2,571`（`61.42%`）** 的泰语词元；而 **5 款 `248K` 新一代模型** 则将不可达泰语词元扩大至 **`3,692 / 5,741`（`64.31%`）**，同时重创缅甸语与高棉语词表。*

> **安全警告（`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`）：** 严禁在不重新训练的情况下直接向已训练检查点的 `pre_tokenizer.Split` 热修补 `\p{M}`。恢复被截断的合并规则会立即把线上推理路由至从未更新的尾坍缩嵌入行（`cos >= 0.985`）。请务必在 **预训练初始化权重前** 将 `script-xray` 作为门控；对已发布权重应清理死行而非原地改写 `tokenizer.json`。

---

## 1. 核心发现与审计范围（`40` 审计模型 + `4` 诚实跳过）

全部指标均于离线 CPU 环境通过 `cs-weight-forensics --threads 4 --json script-xray <tokenizer.json> --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"` 实测生成（`$0.00` GPU 花费，零 `.safetensors`/`.bin`/`.pt`/`.gguf`/`.onnx` 下载）：

1. **六款泰国与东南亚模型实现 100.00% 泰语词元可达（`0` 个不可达泰语词元）：**
   - `typhoon-ai/typhoon2.1-gemma3-4b`（原 `scb10x/typhoon2.1-gemma3-4b`，`sentencepiece_metaspace`）：**`2,177 / 2,177`** 泰语词元全部可达（泰、老挝、高棉、缅甸、越南、阿拉伯、天城、孟加拉、泰米尔与中日韩 10 种文字均 `0` 不可达；泰语基准句 `15` 词元）。
   - `aisingapore/Gemma-SEA-LION-v4-27B-IT`（`sentencepiece_metaspace`）：**`2,177 / 2,177`** 泰语可达（全部 10 种非拉丁/中日韩文字 `0` 不可达；`15` 词元）。
   - `aisingapore/Gemma-SEA-LION-v5-E2B`（`sentencepiece_metaspace`）：**`2,177 / 2,177`** 泰语可达（泰、老挝、高棉、缅甸、越南、阿拉伯与天城文均 `0` 不可达；`15` 词元）。
   - `aisingapore/Nemotron-SEA-LION-v5-E4B`（`sentencepiece_metaspace`）：**`2,177 / 2,177`** 泰语可达（泰、老挝、高棉、缅甸、越南、阿拉伯与天城文均 `0` 不可达；`15` 词元）。
   - `aisingapore/Gemma-SEA-LION-v3-9B-IT`（`sentencepiece_metaspace`）：**`1,287 / 1,287`** 泰语可达（全部 11 种受审文字 `0` 不可达；`16` 词元）。
   - `SeaLLMs/SeaLLM-7B-v2.5`（`pm_aware_native: true`，Gemma-256k 谱系）：**`1,287 / 1,287`** 泰语可达（全部 11 种受审文字 `0` 不可达；`16` 词元）。
2. **`151K` Qwen 队列（`20` 款泰国/东南亚模型 + `3` 款全球基线）：**
   - 来自四个机构的 **10 款泰国发布模型逐字节共享 `Qwen/Qwen3-4B` 的 `tokenizer.json`（`aeb13307a71acd8f`，`151,669` 词表，`151,387` 合并规则）**：`typhoon-ai/typhoon2.5-qwen3-4b`、`typhoon-ai/typhoon2.5-qwen3-30b-a3b`、`typhoon-ai/typhoon-translate1.5-4b`、`KBTG-Labs/THaLLE-0.2-ThaiLLM-8B-fa`、`KBTG-Labs/ThaiLLM-8B-Instruct`、`ThaiLLM/ThaiLLM-8B`、`ThaiLLM/ThaiLLM-30B`、`nectec/pathumma-thaillm-8b-think-3.0.0`、`nectec/Pathumma-ThaiLLM-qwen3-8b-it-2.0.0` 与 `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview`。
   - 连同 `KBTG-Labs/THaLLE-0.1-7B-fa`、`openthaigpt/openthaigpt1.5-7b-instruct`、`openthaigpt/openthaigpt-1.6-72b-instruct`、`openthaigpt/openthaigpt-r1-32b-instruct`、`SeaLLMs/SeaLLMs-v3-7B-Chat`、`SeaLLMs/SeaLLMs-v3-1.5B-Chat`、`sail/Sailor2-1B`、`sail/Sailor2-8B`、`sail/Sailor2-8B-Chat`、`sail/Sailor2-20B` 及 3 个全球基线在内，全部 23 个模型均有 **`1,579 / 2,571`（`61.42%`）** 泰语词元不可达（`1,578` 预分词截断 + `1` 残缺 UTF-8）。反事实 `--simulate-pm-fix` 可恢复 **`1,578`** 个词元并将句长从 **`26 -> 12`（`-53.85%`）**。
3. **`248K` 队列（`5` 款模型）使沉没泰语词表翻倍：**
   - `nectec/Pathumma-llm-text-4.0.0`、`nectec/Pathumma-llm-vision-3.0.0-preview`、`aisingapore/Qwen-SEA-LION-v5-9B`、`aisingapore/Qwen-SEA-LION-v5-27B` 与 `aisingapore/Qwen-SEA-LION-v5-397B-A17B-Plus` 将泰语词表扩展至 `5,741` 项（总词表 `248,070`–`248,077`），但仍有 **`3,692 / 5,741`（`64.31%`）** 泰语词元在 `cl100k_blind` 下不可达（仅 `2,049` 可达），同时伴随 **`71 / 147`（`48.30%`）** 缅甸语与 **`16 / 79`（`20.25%`）** 高棉语截断。开启 `--simulate-pm-fix` 可恢复 **`3,683`** 个泰语词元并将句长从 **`26 -> 11`（`-57.69%`）**。

---

## 2. 泰国开源大语言模型花名册（`19` 款已审计）

下表列出全部 19 款泰国开源模型锁定的 Hugging Face 提交哈希与 `tokenizer.json` SHA-256 前缀（16 位十六进制）：

| 模型仓库（Repository） | 锁定提交 (`12-hex`) | `tokenizer.json` (`16-hex`) | 预分词器类别 | 词表规模 | 泰语可达 / 总计 | 泰语不可达 | `pm_fix` 恢复 | 泰语分词 (`base->fix`) | 追踪 `"ที่"/"เป็น"/"ไม่"` |
| :--- | :--- | :---: | :--- | ---: | :---: | ---: | ---: | :---: | :---: |
| `typhoon-ai/typhoon2.1-gemma3-4b` *(原 `scb10x`)* | `449413dcc824` | `a872e3bb510a751b` | `sentencepiece_metaspace` | 262,145 | **2,177 / 2,177** | **0 (0.00%)** | 0 | `15 -> 15` (0.00%) | `1/1/1 -> 1/1/1` |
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
| `openthaigpt/openthaigpt-1.0.0-7b-chat` | `7412d9790820` | `c3be8672a66edeb9` | `other` *(merge-shadowed)* | 41,075 | 1,400 / 8,299 | 6,899 (83.13%) | 0 | `12 -> 12` (0.00%) | `1/1/1 -> 1/1/1` |
| `openthaigpt/openthaigpt-1.6-72b-instruct` | `9dc3e43e8fae` | `9c5ae00e602b8860` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-r1-32b-instruct` | `3e3512936b3c` | `e20ddafc659ba902` | `cl100k_blind` | 151,665 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |
| `openthaigpt/openthaigpt-thaillm-8b-instruct-v0.7.2-research-preview` | `7b346b703b7f` | `aeb13307a71acd8f` | `cl100k_blind` | 151,669 | 992 / 2,571 | 1,579 (61.42%) | 1,578 | `26 -> 12` (-53.85%) | `2/2/2 -> 1/1/1` |

跨机构指纹聚集极为显著：来自 4 个团队的 `10` 款泰国模型共享完全相同的 `Qwen/Qwen3-4B` `tokenizer.json`（`aeb13307a71acd8f`），`openthaigpt1.5-7b-instruct` 与 `Qwen2.5-3B-Instruct` 共享 `c0382117ea329cdf`，`THaLLE-0.1-7B-fa` 与 `SeaLLMs-v3-7B-Chat` 共享 `a12e3ba5d5e0ad17`；仅 `typhoon2.1-gemma3-4b` 实现零泰语截断。

---

## 3. 东南亚区域模型（`15` 款）与全球基线（`6` 款）

将 15 款东南亚区域模型与 6 款全球基线并排对比可见，即便出自同一实验室，预分词器选型依然直接决定词表生死：

| 区域与模型仓库 | 锁定提交 (`12-hex`) | `tokenizer.json` (`16-hex`) | 类别 | 词表规模 | 泰语不可达 | 缅甸语不可达 | 高棉语不可达 | 泰语分词率 |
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

在 AI Singapore 同一实验室的 SEA-LION v5 系列中形成了鲜明对比：`Gemma-SEA-LION-v5-E2B` 与 `Nemotron-SEA-LION-v5-E4B` 保留 SentencePiece Metaspace，在泰语（`0 / 2,177`）、缅甸语（`0 / 507`）和高棉语（`0 / 599`）全部实现零不可达；而同期的 `Qwen-SEA-LION-v5-{9B,27B,397B-A17B-Plus}` 因沿用 `cl100k_blind`，导致泰语（`64.31%`）、缅甸语（`48.30%`）和高棉语（`20.25%`）大面积失效。`Nemotron-SEA-LION-v4.8-30B-A3B`（`o200k_pm_aware`）泰语损失极低（`4 / 567` = `0.71%`），但在缅甸语中存在 **`107 / 234`（`45.73%`）** 的 `IncompleteUtf8` 不可达条目。

---

## 4. 跨文字东南亚审计、特殊失效案例与诚实跳过项

除 `\p{M}` 预分词截断外，全量审计还捕获了两类独立失效模式与四项因缺少根目录 `tokenizer.json` 而诚实跳过的候选模型：

1. **`openthaigpt/openthaigpt-1.0.0-7b-chat`（`unreachable_merge_shadowed`）：** 虽开启 `pm_aware_native: true`（`"ที่"`/`"เป็น"`/`"ไม่"` 均为 `1` 词元，句长 `12`），但扩充的泰语词表中高达 **`6,899 / 8,299`（`83.13%`）**（以及 `15 / 15` 缅甸语、`6 / 6` 高棉语）被更早的 BPE 合并规则遮蔽而永远无法生成。
2. **`nectec/Pathumma-vision-3.1.0`（`IncompleteUtf8` 字节坍缩）：** 采用 `gpt2_bytelevel_blind`（`72,505` 词表），导致 **`83 / 84`（`98.81%`）** 泰语、**`158 / 158`（`100.00%`）** 缅甸语和 **`110 / 111`（`99.10%`）** 高棉语成为残缺 UTF-8 片段，退化至字节级分词（`118` 词元，`"ที่"/"เป็น"/"ไม่"` 拆为 `6 / 8 / 6` 词元）。
3. **`248K` 队列的跨文字连带损失：** 同一 `\p{M}` 缺陷还使 5 款 `248K` 模型损失了 `2 / 37` 老挝语、`264 / 8,816` 阿拉伯语、**`677 / 959` 天城文（`70.59%`）**、**`319 / 531` 孟加拉语（`60.08%`）** 与 **`172 / 268` 泰米尔语（`64.18%`）**。

| 跳过的候选仓库 | 锁定提交 (`12-hex`) | 状态 | 实际仓库文件结构 |
| :--- | :--- | :--- | :--- |
| `nectec/Pathumma-llm-text-1.0.0` | `8220e1f3b0ad` | `skipped_no_tokenizer_json` | 仅含传统 `vocab.json` + `merges.txt` + `tokenizer_config.json`，无 `tokenizer.json`。 |
| `nectec/Pathumma-llm-text-qwen4-35b-a3b-4.1.0` | `7152ee4443b4` | `skipped_no_root_tokenizer_json` | 使用自定义 `tiktoken.model` + `tokenization_qwen4.py`，仅子目录含 `tokenizer-compat/tokenizer.json`。 |
| `ThaiLLM/ThaiLLM-27B-Prescreen` | `7e97fc3fb579` | `skipped_no_tokenizer_json` | 纯 LoRA 适配器仓库（`adapter_config.json` + `adapter_model.safetensors`）。 |
| `typhoon-ai/khammoon` | `52e6550d3cd4` | `skipped_no_tokenizer_json` | 词元分类模型，仅包含 `vocab.json`。 |

---

## 5. 预训练前建设性修复与热修补禁区

1. **在预训练前向 `pre_tokenizer.Split` 补齐 `\p{M}`：** 将 `\p{L}+` 替换为 `[\p{L}\p{M}]+`（对齐 `o200k_pm_aware` 与 `deepseek_v3_pm_aware`），保证泰语及东南亚文字的元音与声调符号在 BPE 合并前始终附着于基辅音。
2. **在 Gemma / Nemotron 基座上保留 SentencePiece Metaspace：** `typhoon2.1-gemma3-4b`、`Gemma-SEA-LION-v3/v4/v5` 与 `Nemotron-SEA-LION-v5-E4B` 通过 Metaspace 彻底规避正则预切分缺陷，保住 `100.00%` 泰语词元可达率。
3. **在训练前将 `cs-weight-forensics script-xray` 设为 CI 门控：** 在投入 GPU 算力前拦截 `\p{M}` 遗漏、`IncompleteUtf8` 碎片与 `unreachable_merge_shadowed` 冲突。
4. **严禁对已训练权重热修补 `tokenizer.json`（`UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS`）：** 已发布模型应使用 WeightSeal Tier A1 清理死行，或在修正预分词器后重新训练嵌入层。

---

## 6. 零 GPU 本地复现来源（`$0.00`）

可通过开源 Pure-Rust 工具 [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics)（`#![forbid(unsafe_code)]`，零网络依赖）在本地 CPU 上完整复现全部 40 项审计：

```bash
cs-weight-forensics --threads 4 --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"
```

---

*由 **NoHuman Lab** 构建（`1 · 6 · 1` 架构 — 泰国曼谷）· [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · `security@nohumanlab.com` · 浏览 [全部研究档案](https://nohumanlab.com/zh/posts/).*

## 如何引用本技术报告 (NHL-TR-2026-08)

```bibtex
@techreport{nohumanlab2026sea_tokenizer_index_zh,
  author      = {{NoHuman Lab}},
  title       = {{2026 泰国与东南亚开源大语言模型分词器健康指数（40 款锁定模型，\$0.00 GPU）}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-08},
  year        = {2026},
  month       = dec,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/}
}
```

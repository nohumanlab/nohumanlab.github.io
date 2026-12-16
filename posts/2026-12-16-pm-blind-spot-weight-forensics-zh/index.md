<!-- Canonical: https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/ (en) · https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/ (th)
- **Published:** 2026-12-16
- **Updated:** 2026-12-17

# `\p{M}` 盲区：缺失一个 Unicode 字符类如何冻结开源大模型 `61%` 的泰语词表

**作者：NoHuman Lab** · 2026 年 12 月 16 日 · [nohumanlab.com](https://nohumanlab.com/zh/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [English (EN)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/) · [全部研究档案](https://nohumanlab.com/zh/posts/)

*当一个开源大语言模型的词嵌入矩阵中出现 `1,579` 个沿同一未训练尾向量坍缩的泰语“死行”（`cos >= 0.985`），导致 `2,571` 个泰语词元仅有 `992` 个激活时，直觉往往归咎于训练语料不足。然而，即便是面向东南亚语言的微调模型 `SeaLLMs-v3-1.5B-Chat`（`1,585` 个死行）与 `DeepSeek-R1-Distill-Qwen-1.5B`（`1,614` 个死行）也未能唤醒这些词元。我们以零 GPU 算力（`$0.00`）运行 Pure-Rust 审计引擎（`cs-weight-forensics script-xray`，`#![forbid(unsafe_code)]`）横跨 **14 个锁定版本的开源分词器** 与 **11 组 Unicode 文字系统**，并将结果与 **5 个泰语审计 SafeTensors 检查点**（隶属于 **8 模型、`24.42B` 参数、`48.85 GB`、峰值 RSS `< 300 MiB`** 队列）对齐后，锁定了数学层面上的精确根因：`pre_tokenizer.Split` 正则表达式中缺失了 Unicode 组合标记类 `\p{M}`。*

---

## 1. `tokenizer.json` 内部的截断机制

在 `151,936` 行词嵌入矩阵（`151,643` 核心词表）的 Qwen 家族模型（`Qwen2.5-3B-Instruct`、`Qwen3-4B`、`SeaLLMs-v3-1.5B-Chat`、`DeepSeek-R1-Distill-Qwen-1.5B`）中，全部 `2,571/2,571`（`100%`）个泰语词元均在 `model.merges`（`151,387` 条合并规则）中拥有完整有效的 BPE 合并推导。第 `123,572` 号规则明确定义了 `"ท" + "ี่" -> "ที่"`（`ID 123828`）。

但随模型发布的 `pre_tokenizer.Split` 正则表达式采用了 GPT 风格的 `cl100k` 语法：

```text
(?i:'s|'t|'re|'ve|'m|'ll|'d)|[^\r\n\p{L}\p{N}]?\p{L}+|\p{N}| ?[^\s\p{L}\p{N}]+[\r\n]*|\s*[\r\n]+|\s+(?!\S)|\s+
```

其中的 `\p{L}+` 遗漏了 `\p{M}`（`Nonspacing_Mark`、`Spacing_Mark`、`Enclosing_Mark`）。在 NFC 规范化的英文文本中很少出现 `\p{M}`；但在泰语、老挝语、高棉语、缅甸语、天城文、孟加拉语、泰米尔语、带音标阿拉伯语以及 NFD 越南语中，所有上下元音符号与声调标记均属于 `\p{M}`：

- `"ที่"`（`U+0E17 U+0E35 U+0E48`）在进入 BPE 前即被切碎为 `["ท", "ี่"]` -> 输出 `[35884, 47171]`，永远绕过 `ID 123828`。
- `"เป็น"` 被切碎为 `["เป", "็น"]` -> `[123900, 123909]`，绕过 `ID 124027`。
- `"ไม่"` 被切碎为 `["ไม", "่"]` -> `[86032, 18625]`，绕过 `ID 124033`。

由于 BPE 合并绝不跨越预分词切片边界，**`1,578` 个多标记泰语整词（`61.38%`）——外加 `1` 个残缺 UTF-8 条目（`ID 139793`），合计 `1,579` 个（`61.42%`）——在数学上不可达**。同一正则还截断了 `75/3,635` 个带音标阿拉伯语词元（含残缺 UTF-8 共 `2.09%` 不可达）、`1` 个中日韩异体字选择符条目（`ID 119349`），以及各 `1` 个经 `NFC` 分解的天城文与孟加拉语条目（`ID 149312`、`ID 149527`）。

---

## 2. Pure-Rust 审计方法（`script-xray` 与 `--simulate-pm-fix`）

`cs-weight-forensics`（`Apache-2.0` 开源核心 + `WeightSeal Enterprise` 气隙净化引擎）在 CPU 上全离线运行（零网络与 TLS 依赖库、`O_NOFOLLOW | O_NONBLOCK` 安全打开、以 `<= 16 MiB` 分片流式扫描张量实现 `82.70%–98.51%` I/O 跳过）。

`script-xray` 逐层解析 `tokenizer.json` 的 `normalizer`（Unicode 15.0 NFC 与字符串替换）、`pre_tokenizer`（`Split`、`ByteLevel`、`Digits`、`Metaspace`）、`model.vocab`、有序 `model.merges`（兼容 `legacy_string` 与 `pair_array`）、`ignore_merges`、`byte_fallback` 与 `decoder`，将每个非特殊词元划分为五种互斥状态：`DirectlyReachable`、`UnreachablePreTokenizerSplit`、`UnreachableMergeShadowed`、`UnreachableNoMergeRule` 与 `UnreachableIncompleteUtf8`。

反事实开关 `--simulate-pm-fix` 在保持 `model.vocab` 与 `model.merges` 完全不变的前提下将 `\p{L}` 扩展为 `[\p{L}\p{M}]`，并在 12 句确定性基准语料上量化词元恢复率与分词率（fertility）变化。

---

## 3. 横跨 14 款开源模型的五大分词器谱系

| 模型 | 分词器谱系 | 词表规模 | 泰语被截断 / 总计 (不可达) | 阿拉伯语被截断 / 总计 | 泰语分词数 | 阿拉伯语分词数 | 越南语 NFD 切片 |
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
| `gpt-oss-20B` (`o200k`) | `o200k_pm_aware` | 200,019 | 0 / 1,561 (16) | 0 / 8,044 | 18 (原生) | 63 (原生) | 15 (原生) |
| `Mistral-Nemo-2407` | `o200k_pm_aware` | 131,072 | 0 / 567 (4) | 0 / 9,444 | 25 (原生) | 53 (原生) | 15 (原生) |
| `DeepSeek-V3` | `deepseek_v3_pm_aware` | 128,815 | 0 / 1,267 (20) | 0 / 3,190 | 17 (原生) | 58 (原生) | 15 (原生) |
| `Typhoon-2.1-Gemma3-4B` | `sp_metaspace` | 262,145 | 0 / 2,177 (0) | 0 / 8,300 | 15 (原生) | 53 (原生) | 1 (原生) |
| `Mistral-7B-v0.3` | `sp_metaspace` | 32,768 | 0 / 57 (0) | 0 / 70 | 61 (原生) | 88 (原生) | 1 (原生) |

1. **词表与正则错配的 `cl100k_blind`（Qwen 家族）：** 四个基于 Qwen 的模型共享逐字节一致的 `model.vocab`（`e5777b24...`）、`model.merges`（`33ac6214...`）与处理流水线（`2bf6e8de...`）。开启 `--simulate-pm-fix` 可完整恢复 **`1,578/1,578` 个泰语词元**（不可达率从 `61.42% -> 0.04%`）与 **`73/75` 个阿拉伯语词元**（`2.09% -> 0.08%`），使标准泰语与阿拉伯语句长分别压缩 **`53.85%`**（`26 -> 12` 词元）和 **`22.50%`**（`80 -> 62` 词元），而零 `\p{M}` 对照组（CJK `22 -> 22`、Latin `14 -> 14`）保持 `0.0%` 变动。
2. **原生盲训 `cl100k`（`Llama-3.1-8B-Instruct`、`OLMo-2-0425-1B`）：** 直接在缺少 `\p{M}` 的正则下训练 BPE，因而词表从未学出完整泰语整词（`exact_vocab_token_id = null`），反而固化了跨边界粘连碎片（如 `"็นท"`、`"่ได"`、`"้ม"` 或将天城文句末双竖线 `U+0964` 粘入 `ID 101130`）；缺少 `NFC` 规范化还导致 NFD 越南语从 `15` 块碎裂为 `33` 块（`18 -> 52` 词元）。
3. **传统 `GPT-2` 盲正则（`GPT-2`、`OLMoE-1B-7B`、`SmolLM2-1.7B`）：** 仅有 `0–30` 个泰语词元，泰语退化为 `64–120` 字节级词元，缅甸语达到 `186` 词元（`3.00` 词元/字符）。
4. **现代 `\p{M}` 感知正则（`gpt-oss-20B`、`Mistral-Nemo-2407`、`DeepSeek-V3`）：** 11 种文字系统均实现 `0` 正则截断，但多字节 BPE 仍遗留大量 `IncompleteUtf8` 碎片，其中缅甸语在 `Mistral-Nemo-2407` 占 **`107/234`（`45.73%`）**，在 `DeepSeek-V3` 占 **`33/61`（`54.10%`）**。
5. **SentencePiece Metaspace（`Typhoon-2.1-Gemma3-4B`、`Mistral-7B-v0.3`）：** 零正则截断且零残缺 UTF-8；`Typhoon-2.1` 在全部 10 个非拉丁/CJK 文字系统实现 **`0.00%` 不可达**（`2,177/2,177` 泰语全激活）与最优压缩率（泰语 `15`、天城文 `12`、孟加拉语 `10`）。

---

## 4. `2x2` 权重空间联合实证（5 个 SafeTensors 检查点）

我们将 `script-xray` 与 `thai-xray` 的 `.safetensors` 词嵌入范数及共线坍缩聚类（`cos >= 0.985`）联合对齐，覆盖 **5 个完成泰语权重审计的检查点**（所有权重死行统计严格限定于此 5 个扫描过 `.safetensors` 的模型；其余 9 个模型仅基于 `tokenizer.json` 审计）：

| 检查点（`.safetensors`） | 泰语词元总数 | 激活 (`cos < 0.985`) | 死行坍缩 (`cos >= 0.985`) | 可达且激活 | 可达但死行 |
|---|---:|---:|---:|---:|---:|
| `Typhoon-2.1-Gemma3-4B` | 2,177 | 2,177 | 0 | 2,177 | 0 |
| `Qwen2.5-3B-Instruct` | 2,571 | 992 | 1,579 | 992 | 0 |
| `Qwen3-4B` | 2,571 | 992 | 1,579 | 992 | 0 |
| `SeaLLMs-v3-1.5B-Chat` | 2,571 | 986 | 1,585 | 986 | >= 6 |
| `DeepSeek-R1-Distill-Qwen-1.5B` | 2,571 | 957 | 1,614 | 957 | >= 35 |

在 `Qwen2.5-3B` 与 `Qwen3-4B` 中，`992` 个直接可达泰语词元与 `992` 个激活嵌入行呈现 **`1:1` 精确对应**，而 `1,578` 个正则截断词元 + `1` 个残缺 UTF-8 词元亦与 `1,579` 个共线死行（`L2` 范数 `0.405` 与 `0.365`，对比参照中位数 `1.115` 与 `1.128`）**`1:1` 对应**。由鸽巢原理可知，`SeaLLMs-v3`（`1,585` 死行）与 `DeepSeek-R1-Distill`（`1,614` 死行）还暴露出至少 **`6`** 与 **`35`** 个“可达但未训练”词元，且东南亚语料微调同样无法唤醒任何被 `\p{M}` 截断的行。

---

## 5. 严禁热修补的安全边界与 `WeightSeal` 净化

> **严禁对已训练权重热修补（UNSAFE TO HOT-PATCH TRAINED WEIGHTS）：** 切勿在未重新训练的情况下直接修改已发布检查点的 `tokenizer.json` 补入 `\p{M}`。强行恢复整词输出会立即将推理路由至从未接受梯度更新的坍缩死行（`ID 123828` `"ที่"`、`ID 124027` `"เป็น"`、`ID 124033` `"ไม่"`，`cos >= 0.985`）。

工程落地应严格分为前后两道关口：

1. **预训练准入关口（`cs-weight-forensics script-xray`，`Apache-2.0` 开源版）：** 在投入 GPU 算力前扫描 `tokenizer.json`，提前修复 `\p{M}` 盲区与 `IncompleteUtf8` 碎片。
2. **训练后净化与显存分级（`WeightSeal Enterprise` + `moe-audit`）：** 已在 **8 模型（`24.42B` 参数、`48.85 GB`、峰值 RSS `43.50–299.67 MiB`）** SafeTensors 队列上完成验证：
   - **入库前异常拦截（`audit-safety`）：** 在零 Pickle / `NaN` 漏报下检出高达 `111.94x`（`Qwen2.5-3B`）与 `52.00x`（`OLMoE-1B-7B`）的矩阵行范数异常峰值。
   - **`WeightSeal Tier A1`（`OLMo-2-0425-1B`，`2.97 GB`）：** 双见证分区标定 `29` 个候选行，经 `ChaCha20` 清除 **`18`** 个确认死行并保留 **`11`** 个边界行，实测 **`0.0` 激活对数几率差异**、Softmax **`KL = 3.235e-12`** 与 **`10,000 bps` Top-1 一致率**，并签发离线混合后量子 **`Ed25519 + ML-DSA-65`**（`FIPS 204`）证书。
   - **离线 MoE 专家分级（`moe-audit`，`OLMoE-1B-7B-0924`）：** 将 `1,024` 个专家（`12.88 GB`）划分为 `46` 个 HBM 热专家（`578.81 MB`）与 `978` 个主机内存温专家，在 `299.67 MiB` RSS 下实现 **`95.50%`（`9,550 bps`）VRAM 显存层级压缩**。

如需气隙隔离环境许可或 2–4 周洁净室联合 PoC 评估（`NoHuman Lab` `1 · 6 · 1` 架构），请联系 `hello@nohumanlab.com`（安全披露请联络 `security@nohumanlab.com`）。

---

## 6. 可复现 CLI 命令与 `v0.1.0` 发布校验

可在零 GPU 费用（`$0.00`）下使用开源 Pure-Rust 仓库（`https://github.com/nohumanlab/cs-weight-forensics`，锁定提交 `49e8ef778ec6d72aa8c58e065d30a978d725cab5`）完整复现：

```bash
# 对任意锁定的 tokenizer.json 执行跨 11 种文字系统审计与 --simulate-pm-fix 反事实模拟
cs-weight-forensics --json script-xray /path/to/tokenizer.json \
  --scripts all --simulate-pm-fix --trace "ที่" --trace "เป็น" --trace "ไม่"

# 基于 paper/raw-cross-script-results.json 确定性重绘 Pure-Rust 矢量图
cargo run --offline -p cs-wf-ctscan --example render_paper_figures -- \
  --input paper/raw-cross-script-results.json --out-dir paper/figures
```

| `v0.1.0` 发布制品 | SHA-256 摘要 | 说明 |
|---|---|---|
| `cs-weight-forensics-community-v0.1.0.tar` | `dce12b3961387429c45252f7409c5b8fa3fdc79cdce9f7c00e9ac9705a3172c0` | Apache-2.0 洁净室源码（`40/40` 测试全过，零泄漏） |
| `arxiv-submission-v0.1.0.tar` | `0b3e3c329fc195d7ec69bcf080f747427a5d4fbafcbcaa288ba4c575653b7697` | 纯 ASCII `pdflatex` 双栏 LaTeX 归档 |
| `The_pM_Blind_Spot_CS_WeightForensics_2026.pdf` | `7bbb67ac448cb7bf764a8ddd501092c750b49b3defdaefd68605791180e39cb5` | Typst 编译预印本（`283,178` 字节） |

---

## 7. 14 款开源模型 HuggingFace 锁定版本附录

| 标识 Slug | HuggingFace 仓库 | 锁定提交 SHA-1 | `tokenizer.json` SHA-256 (16-hex) | 合并规则数 |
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

*由 **NoHuman Lab** 构建（`1 · 6 · 1` 架构 — 泰国曼谷）· [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · `hello@nohumanlab.com` · 浏览 [全部研究档案](https://nohumanlab.com/zh/posts/)*

## 如何引用本技术报告 (NHL-TR-2026-05)

```bibtex
@techreport{nohumanlab2026pm_blind_spot_zh,
  author      = {{NoHuman Lab}},
  title       = {{\textbackslash{}p\{M\} 盲区：缺失一个 Unicode 字符类如何冻结开源大模型 61\% 的泰语词表}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-05},
  year        = {2026},
  month       = dec,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/}
}
```

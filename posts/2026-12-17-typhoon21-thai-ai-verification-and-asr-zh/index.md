<!-- Canonical: https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/ (en) · https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/ (th)
- **Published:** 2026-12-17
- **Updated:** 2026-12-17

# Typhoon 2.1 泰语词表合规审计、VISAI 确定性 ASR 对齐与受限联合 PoC 验证框架

**作者：NoHuman Lab** · 2026 年 12 月 17 日 · [nohumanlab.com](https://nohumanlab.com/zh/) · [github.com/nohumanlab/cs-weight-forensics](https://github.com/nohumanlab/cs-weight-forensics) · [English (EN)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/) · [全部研究档案](https://nohumanlab.com/zh/posts/)

*将泰语大语言模型与语音识别（ASR）系统部署到受监管的企业流程时，工程风险往往隐蔽于两个环节：词表因缺失组合标记类导致大量泰语整词在权重中“冻结”，以及语音评估结果随 Python 文本规范化脚本版本产生漂移。延续 [研究档案 #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/) 的跨文字发现，本专论对 **`scb10x/typhoon2.1-gemma3-4b`** 进行端到端权重与词表审计（`2,177 / 2,177` 泰语词元 `100.00%` 激活、零死行、全 10 种文字 `0.00%` 不可达），将其与对齐 **VISAI × Paxa Labs 泰语 ASR 排行榜（`2026-12-01`）** 的 **Pure-Rust (`std`-only) 确定性评估器**结合（横跨 `40` 个模型、`3,220` 条假设，最大 `W-CER` 偏差 `0.0050%`，`678 KB` 静态二进制耗时 `~0.58 s`），并阐述 [`/#collaborate`](https://nohumanlab.com/zh/#collaborate) 四大洁净室联合 PoC 合作轨道。*

> **安全门控与严禁热修补原则（`$0.00` CPU 入库前校验）：** 严禁在未重新训练的情况下直接修改已发布检查点的 `tokenizer.json` 补入 `\p{M}`——强行解锁整词合并会将推理路由至未训练的 `cos >= 0.985` 共线死行。必须在预训练前完成词表可达性与 `.safetensors` 体检，并在语音评测中严格执行 `flags = []` 零训练集重叠纪律。

---

## 1. `Typhoon 2.1` 泰语分词器与权重健康度审计（`scb10x/typhoon2.1-gemma3-4b`）

使用离线 Pure-Rust 工具 [`cs-weight-forensics`](https://github.com/nohumanlab/cs-weight-forensics)（`#![forbid(unsafe_code)]`、`O_NOFOLLOW | O_NONBLOCK`、`<= 16 MiB` 分片流式扫描）审计锁定提交 `449413dcc824`（`tokenizer.json` SHA-256 前缀 `a872e3bb510a751b`，`3.88B` 参数 / `7.76 GB` 权重）：

- **SentencePiece Metaspace 全量可达：** 在 `262,145` 词表与 `514,906` 条 `pair_array` 合并规则下，**全部 `2,177 / 2,177`（`100.00%`）泰语词元均直接可达且处于激活状态**（`0` 正则截断、`0` 残缺 UTF-8、`0` 个 `cos >= 0.985` 死行）。
- **跨 10 种非拉丁与 CJK 文字零盲区：** `Typhoon 2.1` 在全部 10 组非拉丁和 CJK 文字测试中实现 **`0.00%` 不可达率**。
- **泰语标准句压缩效率（Fertility）：** 针对 `60` 字符标准泰语句，`Typhoon 2.1` 仅输出 **`15` 个词元（`1.07` 词元/词）**，完整保留高频整词（`"ที่"` -> `ID 5332`、`"เป็น"` -> `ID 15319`、`"ไม่"` -> `ID 18351`）。
- **入库前安全与极低内存占用：** 对 `7.76 GB` 权重执行结构与数值异常扫描的峰值 RSS 仅 **`240.07 MiB`**，检出 **`0` 项入库前安全异常**（零 Pickle 风险、零 `NaN`/`Inf`）。

---

## 2. `\p{M}` 盲区对照与“严禁热修补”安全边界

将 `Typhoon 2.1` 与四款共享 `151,936` 行 Qwen 词表的模型（`Qwen2.5-3B-Instruct`、`Qwen3-4B`、`SeaLLMs-v3-1.5B-Chat`、`DeepSeek-R1-Distill-Qwen-1.5B`）对照（完整 14 模型跨文字推导见 [研究档案 #2026-05](https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/)）：

| `.safetensors` 审计检查点 | 分词器谱系 | 泰语词元 | 激活 (`cos < 0.985`) | 死行坍缩 (`cos >= 0.985`) | `\p{M}` 截断 | 泰语句子分词数 |
|---|---|---:|---:|---:|---:|---|
| **`scb10x/typhoon2.1-gemma3-4b`** | **SentencePiece Metaspace** | **2,177** | **2,177 (`100.00%`)** | **0** | **0 (`0.00%`)** | **15 词元 (`1.07`/词)** |
| `Qwen/Qwen2.5-3B-Instruct` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` 模拟) |
| `Qwen/Qwen3-4B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 992 | 1,579 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` 模拟) |
| `SeaLLMs/SeaLLMs-v3-1.5B-Chat` | `cl100k_blind` (`\p{L}+`) | 2,571 | 986 | 1,585 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` 模拟) |
| `deepseek-ai/DeepSeek-R1-Distill-Qwen-1.5B` | `cl100k_blind` (`\p{L}+`) | 2,571 | 957 | 1,614 | 1,578 (`61.38%`) | 26 -> 12 (`-53.85%` 模拟) |

由于 `cl100k` 预分词正则仅匹配 `\p{L}+` 而缺失 `\p{M}` 组合标记，`"ที่"`（`U+0E17 U+0E35 U+0E48`）、`"เป็น"` 与 `"ไม่"` 在进入 BPE 合并前即被截断（`["ท", "ี่"]` -> `[35884, 47171]`）。即便面向东南亚语料继续微调（如 `SeaLLMs-v3`，仍余 `1,585` 个死行），梯度也无法触及被阻断的整词行（`ID 123828`、`124027`、`124033`）。反事实 `--simulate-pm-fix` 证实修正 `\p{M}` 可在词表不变下将泰语句压缩 **`-53.85%`**（`26 -> 12` 词元），但仅能作为**预训练准入门控**而非热修补方案。

---

## 3. Pure-Rust 确定性泰语 ASR 评估（VISAI 6 组完全对齐）

为消除 Python 文本规范化与依赖漂移，我们以 **Pure-Rust (`std`-only、`#![forbid(unsafe_code)]`)** 实现对齐 **VISAI × Paxa Labs 泰语 ASR 排行榜** 的确定性评测引擎：

1. **6 组权重与 `Core` 指标：** 按 `close`（`25%`）、`tvspeech`（`17.5%`）、`gs2`（`17.5%`）、`fleurs`（`15%`）、`isan`（`15%`）、`far`（`10%`）加权计算 `W-CER`，并输出 `core = (read + video + meeting) / 3`。
2. **口语/书面语泰语规范化器：** 执行 Unicode NFC、`เเ -> แ`、`ํา -> ำ`、泰文数字 `๐-๙ -> 0-9` 折叠、孤立组合标记剥离、声调与元音顺序重排、重复标记去重及口语数字/`ๆ`（`maiyamok`）展开。
3. **`O(n)` 字符级 Levenshtein SDI 与 4 类失效分类器：** 支持多参考答案最小编辑距离匹配，并精确标注 `empty`、`wrong_script`（`ref >= 80%` 泰语字符且 `hyp < 50%`）、`runaway`（`hyp > 2 * ref + 10`）与 `truncated`（`!empty && ref >= 10 && hyp < ref / 2`）。

编译后的 **`678 KB` 静态二进制**（`lto="fat"`、`codegen-units=1`、`panic="abort"`）在 **`~0.58 s`** 内完成 **`2026-12-01` VISAI 快照（`40` 个模型、`3,220` 条假设）** 的全量校验：

| 对齐维度（`VISAI 2026-12-01`） | 实测对齐结果 | 说明 |
|---|---|---|
| **Reference 规范化精确一致率** | **`50 / 50`（`100.00%`）** | 抽样参考文本与 VISAI 完全逐字匹配 |
| **未截断假设规范化一致率** | **`3,216 / 3,220`（`99.88%`）** | 其余 `3/4` 差异来自 JSON 展示截断的超长重复串 |
| **编辑距离（`e`）精确一致率** | **`3,219 / 3,220`（`99.97%`）** | `O(n)` Levenshtein SDI DP 与官方统计高度对齐 |
| **单模型 CER 偏差（`40` 模型）** | **均值 `0.0004%` / 最大 `0.0154%`** | 远优于 `±0.10%` 工程容差 |
| **榜单 `W-CER` / `Core` 最大偏差** | **`0.0050%` W-CER / `0.0067%` Core** | 全榜单 `40` 模型在两位小数精度内完全一致 |

---

## 4. VISAI `2026-12-01` 基线格局、`flags = []` 洁净纪律与离线 Edge ASR 研发

`2026-12-01` VISAI 榜单数据清晰呈现了商业 API、开源大模型与端侧小模型之间的精度差距，也凸显了 **`flags = []`（零训练集重叠）** 的重要性：

| VISAI 排名（`2026-12-01`） | 模型 | 类型 / 参数 | `W-CER` | `Core` | `Far` | 重叠审计标记（`flags`） |
| :---: | :--- | :--- |---:|---:|---:|---|
| **`#1`** | `microsoft/mai-transcribe-2` | 商业 API | **`13.00%`** | `10.56%` | `39.69%` | `flags = []`（零样本洁净） |
| **`#14`** | **`typhoon-ai/typhoon-asr-qwen-1.7b-ctx`** | **开源（`1.7B`）** | **`19.32%`** | `15.47%` | `61.85%` | **`flags = []`（最佳洁净开源模型）** |
| **`#22`** | `typhoon-ai/typhoon-whisper-large-v3` | 开源（`1.55B`） | `21.40%` | `15.43%` | `84.50%` | `flags = []`（零样本洁净） |
| **`#23`** | `typhoon-ai/typhoon-asr-edge` | 开源（`33M`） | `22.60%` | `17.99%` | `73.77%` | `fleurs-train`、`isan-train`、`lotusdis-train` |

- **严格区分 `flags = []` 与域内微调：** 开源序列中，`typhoon-asr-qwen-1.7b-ctx`（`19.32%` W-CER）与 `typhoon-whisper-large-v3`（`21.40%` W-CER）保持零测试集重叠；而 `typhoon-asr-edge`（`33M`、`22.60%` W-CER）明确标注了 `fleurs-train`、`isan-train` 与 `lotusdis-train`。公开对比时严禁混淆两类基线。
- **Pure-Rust 离线端侧泰语 ASR 持续研发：** 依托上述外部确定性 VISAI 门控，NoHuman Lab 正推进低延迟、全离线 Pure-Rust Edge 泰语 ASR 研发（坚持 `flags = []` 洁净评测、伊桑方言词元保留与英泰混读召回）。

---

## 5. 泰语 AI 限时联合 PoC 合作轨道（`/#collaborate`）

面向泰语基座模型研发团队与金融机构，[`/#collaborate`](https://nohumanlab.com/zh/#collaborate) 提供四条边界清晰的协作轨道：

1. **模型供应链安全与泰语评估（`01 // MODEL HYGIENE & THAI EVAL`）：** 离线 Pure-Rust `.safetensors` 入库前安全扫描（`Typhoon 2.1` 峰值 RSS `240.07 MiB`）、`\p{M}` 词表可达性审计及 6 组泰语 ASR 确定性基准测试（最大 W-CER 偏差 `0.0050%`）。
2. **零信任智能体验证与红队审计（`02 // ZERO-TRUST & RED-TEAM`）：** 基于 `Lean 4 (--trust=0)` 的 Fail-Closed 验证卡匣（`github.com/nohumanlab/triple-kernel-lean4-tcb`），彻底阻断 PoC 虚假绿灯。
3. **GPU 推理算子与算力支持（`03 // SILICON & COMPUTE`）：** Hopper（`SM90`）/ Blackwell（`SM120`）算子调优（`github.com/nohumanlab/hopper-nvfp4-moe-bench` 与上游 SGLang PR `#55424`、`#55476`、`#55576`、`#55579`）及 PTXAS 零溢出审计。
4. **2–4 周洁净室联合 PoC（`04 // SCOPED CO-POC`）：** 三步流程（`01 Align` 15–20 分钟对齐 + 1 页边界说明 -> `02 Baseline` **严格仅限公开权重或合成测试样本、零客户 PII 与零生产凭证** -> `03 Verify & Handoff` 交付 Pure-Rust 工具与确定性 `SHA256SUMS` 校验回执）。

坚持 **`1 · 6 · 1`** 精干实验室拓扑（1 位人类首席架构师、6 位数字心智、1 座分权现实引擎——不提供驻场人力外包或 24×7 企业级生产运维 SLA）。科研与联合 PoC 请联络 `hello@nohumanlab.com`（安全披露请联络 `security@nohumanlab.com`）。

---

*由 **NoHuman Lab** 构建（`1 · 6 · 1` 架构 — 泰国曼谷）· [github.com/nohumanlab](https://github.com/nohumanlab) · [`/#collaborate`](https://nohumanlab.com/zh/#collaborate) · `hello@nohumanlab.com` · 浏览 [全部研究档案](https://nohumanlab.com/zh/posts/)*

## 如何引用本技术报告 (NHL-TR-2026-07)

```bibtex
@techreport{nohumanlab2026typhoon_thai_ai_zh,
  author      = {{NoHuman Lab}},
  title       = {{Typhoon 2.1 泰语词表合规审计、VISAI 确定性 ASR 对齐与受限联合 PoC 验证框架}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-07},
  year        = {2026},
  month       = dec,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/}
}
```

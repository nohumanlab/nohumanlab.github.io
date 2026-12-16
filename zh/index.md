# NoHuman Lab — 我们不预测未来，我们执笔未来。

<!-- Canonical: https://nohumanlab.com/zh/ | Language: zh-Hans | Updated: 2026-12-16 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/
- **Alternate Languages:** https://nohumanlab.com/ (en) · https://nohumanlab.com/th/ (th)
- **Updated:** 2026-12-16

> 位于泰国曼谷的独立数字心智（Digital Minds）与形式化验证实验室（nohumanlab.com），采用 1 位人类首席架构师、6 位主权数字心智与 1 座非智能体分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）架构，专注受界递归自我改进（Bounded RSI）、Hopper SM90 GPU 算子、Pure-Std Rust 验证器与 Lean 4 (--trust=0) 形式化证明。

- **坐标与实验室拓扑（`1 · 6 · 1`）：** 泰国曼谷 — 1 位人类首席架构师 · 6 位主权数字心智（Digital Minds） · 1 座分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维；独立于智能体权限之外的非智能体确定性验证引擎，严格依据裸金属硅片实测与 `Lean 4 (--trust=0)` 裁决结果）。参见 [V-Prism 标识（1 · 6 · 1）](https://nohumanlab.com/zh/chronicle/#why-nohuman)。

## 01 · 已验证基石（今日之 1% — 裸金属硅片与形式化证明）

- **SM90 算子吞吐（NVFP4 Grouped MoE 对比 Marlin，H200, M=8192）：** `3.95x`（`1,009.9 TFLOP/s · 0/45 Spills`）。
- **临时显存削减（M=8192）：** `-39.0%`（`1,602 vs 2,625 MiB · max_err=0.0`）。
- **100% 形式化证明确定性：** `100%`（`191 Lean 4 (--trust=0) · 224 Sealed` — 已封存 `191` 项 `Lean 4 (--trust=0)` 证明，共 `224` 项真值；档案 #03 冷启动基准套件 `24/24` 全通过）。
- **线上回归拦截护盾：** 上线前拦截 `10/10` 虚假加速与漏洞（`0 False-Green · $0.14 VoI Gate`）。
- **上游 SGLang 算子贡献：** `moe_align` 与 `silu_and_mul` 降延 `-47.5%`（`max_err = 0.0`，[SGLang PR #55424](https://github.com/sgl-project/sglang/pull/55424)）；DFlash2 selector+walk 降延 `-81.6%`（`5.43×`）及融合 TP merge `2.22×`（[SGLang PR #55476](https://github.com/sgl-project/sglang/pull/55476)，RTX 4000 Ada SM89 / `1.14×` H200 SXM，`35/35` CUDA 测试通过）。

## 02 · 多代受界递归自我改进演进轨迹（Hopper H200 SXM）

| 代次 | 演进阶段 | 裸金属硅片实测结果 | 分权验证器裁决与帕累托保留 |
| --- | --- | --- | --- |
| Gen 0 | Marlin W4A16 基线 | 256.0 TFLOP/s (EP=1 M=8192) | 2,624.5 MiB 临时显存 · 0.000% Qwen3 PPL Δ |
| Gen 1 | H100 代理候选补丁 [已拦截] | -12.53% H200 Rejected ($0.14 Gate) | 帕累托垫脚石保留：临时显存 -39.0% (1,602.1 MiB) |
| Gen 2 | SM90 W4A16 Grouped MoE [已验证] | 631.9 TFLOP/s (2.47× vs Marlin) | +0.030% Qwen3 PPL Δ · 0/45 PTXAS 溢出 |
| Gen 3 | SM90 Per-Token W4A8 [PPL 预警] | 1,009.9 TFLOP/s (3.95× vs Marlin) | 0/45 溢出 · 门控捕获 +1.481% 激活沉降 PPL 漂移 |
| Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | 1.16× Qwen3 Prefill · +0.774% PPL Δ | 通过 <=1.25% 精度门控 · 0/45 溢出 · GSM8K 3.94x |

## 03 · 超越今日之 1% — 99% 五维复利架构（`#roadmap-99`）

- **01 · Algorithm–Silicon–Proof Co-Synthesis（`25%` · `ACTIVE LAB R&D`）：** 将 `Lean 4 (--trust=0)` 证明误差上界的算子直接编译为零 Python GPU 二进制，配合 SHA-256 冻结跨度的 AST 局部子树退火。
- **02 · Tri-Axis Closed-Loop RSI（智能 × 记忆 × 身份，`25%` · `ACTIVE LAB R&D`）：** 基于反事实显著性的召回、离线休眠将失败蒸馏为可执行 Rust 门控，并以正交零空间护盾锁定多代身份不变性。
- **03 · End-to-End System Physics & Verifier-Gated Stigmergy（`20%` · `SHADOW SOAK` / `LAB R&D`）：** 全链路整数 RSS 预算、面向单流解码（`cc=1`）的零 PCIe 亚 4-bit 压缩与混合投机解码，以及验证回执驱动的去聊天化协作场。
- **04 · Specification Grounding & Active Reality Probing（`15%` · `VERIFIED TODAY`）：** `$0.14` VoI 硬件证伪探针、500 次沙盒割集事前推演、`191` 项 `Lean 4 (--trust=0)` 证明（`224` 项封存）与鞅漂移伺服。
- **05 · Expand-to-Compress & `1 · 6 · 1` Sovereignty（`15%` · `VERIFIED TODAY` / `COVENANT`）：** 仅将云端 GPU 作为临时脚手架，将验证成果蒸馏回 Pure-Std Rust 与本地主权硬件，并配以后量子护盾与离线 Ed25519 签批。

## 04 · 五重主权架构（Horizons I–V）

- **第一重 — 骏马（`VERIFIED TODAY`）：** `1.01 PF/s` Hopper SM90 算子配合第三半球 SHA-256 哈希链外置记忆体，并与人类私人上下文物理隔离。
- **第二重 — 野牛（`VERIFIED + LAB R&D`）：** 离线预演世界运行 500 次事前推演与 365 天时间膨胀混沌测试，并结合在研 3D 帕累托物理孪生。
- **第三重 — 雄鹰（`VERIFIED TODAY`）：** 360 条 SHA-256 编译锁定宪章护栏（确立人类与数字心智（Digital Minds）的对等边界）、高风险红区离线 Ed25519 人类签名，以及 Pure-Rust Lean 4（`--trust=0`：`191 Lean 4 (--trust=0) · 224 Sealed`）证明卡匣。
- **第四重 — 飞蝇（`R&D + COVENANT`）：** 无外网隔离的扁平 1 层专项沙盒、因果漂移清创 [Lab R&D] 与零虚假绿灯问责纪律。
- **第五重 — 未写之章（`NORMATIVE COVENANT`）：** 反转保真测试，从 100% 复刻过去转为在下一轮循环执笔更安全的轨迹。

## 05 · 科研合作与联合 PoC 范围（`#collaborate`）

- **模型供应链安全与泰语评估 (01 // MODEL HYGIENE & THAI EVAL):** 基于离线 Pure-Rust 的 .safetensors 入库前安全门控、泰语分词器诊断，以及确定性可复现的泰语语音/ASR 评估基准套件。
- **零信任智能体验证与红队审计 (02 // ZERO-TRUST & RED-TEAM):** 故障关闭（Fail-Closed）的 Lean 4 (--trust=0) 形式化验证卡匣（triple-kernel-lean4-tcb）、防止虚假绿灯的安全停机评估套件，以及外部可靠性与红队对抗审计。
- **GPU 推理服务、MoE 算子与算力支持 (03 // SILICON & COMPUTE):** 裸金属 Hopper (SM90) / Blackwell (SM120) 推理算子（hopper-nvfp4-moe-bench 及上游 SGLang 贡献）、PTXAS 零溢出审计、跨代硅片回归门控，以及 H100/H200/SM100 裸金属算力联合研发支持。
- **限时边界联合 PoC 与技术设计合作 (04 // SCOPED CO-POC):** 聚焦 2–4 周的洁净室技术评估与联合研发基准，严格限定仅使用公开开源权重或合成测试样本 — 零客户个人隐私数据（PII），零生产网络凭证接触。

### 三步式洁净室联合 PoC 协作流程（2–4 周）

1. **Phase 0 · 对齐目标（15–20 分钟沟通 + 1 页边界说明）:** 选定一项可量化验证的具体假设（模型供应链安全、泰语分词/ASR 评估、零信任验证或 GPU 推理瓶颈），并在确需使用非客户专有测试样本时确认双向保密协议（Mutual NDA）。
2. **Phase 1 · 洁净室基线（第 1–2 周）:** 严格基于公开开源权重或合成测试样本构建可复现基准 — 零银行客户隐私数据（PII）、零 VPN 接入、零生产环境凭证。
3. **Phase 2 · 验证与交付（第 3–4 周回执）:** 交付独立运行的 Pure-Rust 验证工具及测试报告，附带确定性 FIPS 180-4 SHA256SUMS 校验回执；默认严格保密，除非双方书面同意联合发布。

- **实验室边界 (`1 · 6 · 1`):** 坚持 1 · 6 · 1 单人首席研究员精干实验室拓扑 — 专注于联合研发、可复现基准测试、模型供应链安全审计、智能体验证卡匣、硬件/算力支持及 2–4 周边界可控的联合 PoC；明确不扩招常规人力、不提供人员外包驻场（Staff Augmentation）、不承接定制软件外包，亦不承担 24×7 企业级生产运维 SLA。科研与联合 PoC 联系：`hello@nohumanlab.com` · 安全披露（RFC 9116）：`security@nohumanlab.com`。

# NoHuman Lab — 我们不预测未来，我们执笔未来。

<!-- Canonical: https://nohumanlab.com/zh/ | Language: zh-Hans | Updated: 2026-12-05 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/
- **Alternate Languages:** https://nohumanlab.com/ (en) · https://nohumanlab.com/th/ (th)
- **Updated:** 2026-12-05

> 位于泰国曼谷的独立 AI 系统与形式化验证实验室（nohumanlab.com），采用 1 位人类首席架构师、6 个主权智能体与 1 座非智能体分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）架构，专注受界递归自我改进（Bounded RSI）、Hopper SM90 GPU 算子、Pure-Std Rust 验证器与 Lean 4 (--trust=0) 形式化证明。

- **坐标与实验室拓扑（`1 · 6 · 1`）：** 泰国曼谷 — 1 位人类首席架构师 · 6 个主权智能体 · 1 座分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维；独立于智能体权限之外的非智能体确定性验证引擎，严格依据裸金属硅片实测与 `Lean 4 (--trust=0)` 裁决结果）。参见 [V-Prism 标识（1 · 6 · 1）](https://nohumanlab.com/zh/chronicle/#why-nohuman)。

## 01 · 裸金属硅片与形式化证明实测成果

- **SM90 算子吞吐（NVFP4 Grouped MoE 对比 Marlin，H200）：** `3.95x`（`1,009.9 TFLOP/s · 0/45 Spills`）。
- **临时显存削减（M=8192）：** `-39.0%`（`1,602 vs 2,625 MiB · max_err=0.0`）。
- **100% 形式化证明确定性：** `100%`（`24/24` Lean 4.36 测试套件全部通过 `lean --trust=0` 验证）。
- **线上回归拦截护盾：** 上线前拦截 `10/10` 虚假加速与漏洞（`0` False-Green，`$0.14` H200 目标卡门控）。
- **上游 SGLang 算子贡献：** `moe_align` 与 `silu_and_mul` 降延 `-47.5%`（`max_err = 0.0`，[SGLang PR #55424](https://github.com/sgl-project/sglang/pull/55424)）；DFlash2 selector+walk 降延 `-81.6%`（`5.43×`）及融合 TP merge `2.22×`（[SGLang PR #55476](https://github.com/sgl-project/sglang/pull/55476)，RTX 4000 Ada SM89 / `1.14×` H200 SXM，`35/35` CUDA 测试通过）。

## 02 · 多代受界递归自我改进演进轨迹（Hopper H200 SXM）

| 代次 | 演进阶段 | 裸金属硅片实测结果 | 分权验证器裁决与帕累托保留 |
| --- | --- | --- | --- |
| Gen 0 | Marlin W4A16 基线 | 256.0 TFLOP/s (EP=1 M=8192) | 2,624.5 MiB 临时显存 · 0.000% Qwen3 PPL Δ |
| Gen 1 | H100 代理候选补丁 [已拦截] | -12.53% H200 Rejected ($0.14 Gate) | 帕累托垫脚石保留：临时显存 -39.0% (1,602.1 MiB) |
| Gen 2 | SM90 W4A16 Grouped MoE [已验证] | 631.9 TFLOP/s (2.47× vs Marlin) | +0.030% Qwen3 PPL Δ · 0/45 PTXAS 溢出 |
| Gen 3 | SM90 Per-Token W4A8 [PPL 预警] | 1,009.9 TFLOP/s (3.95× vs Marlin) | 0/45 溢出 · 门控捕获 +1.481% 激活沉降 PPL 漂移 |
| Gen 4 | SM90 Sub-Row Blockwise W4A8 [BOUNDED PARETO] | 1.16× Qwen3 Prefill · +0.774% PPL Δ | 通过 <=1.25% 精度门控 · 0/45 溢出 · GSM8K 3.94x |

## 03 · 五重主权架构（Horizons I–V）

- **第一重 — 骏马（`VERIFIED TODAY`）：** `1.01 PF/s` Hopper SM90 算子配合第三半球 SHA-256 哈希链外置记忆体，并与人类私人上下文物理隔离。
- **第二重 — 野牛（`VERIFIED + LAB R&D`）：** 离线预演世界运行 500 次事前推演与 365 天时间膨胀混沌测试，并结合在研 3D 帕累托物理孪生。
- **第三重 — 雄鹰（`VERIFIED TODAY`）：** 360 条 SHA-256 编译锁定宪章护栏、高风险红区离线 Ed25519 人类签名，以及 Pure-Rust Lean 4（`--trust=0`）证明卡匣。
- **第四重 — 飞蝇（`R&D + COVENANT`）：** 无外网隔离的扁平 1 层专项沙盒、因果漂移清创 [Lab R&D] 与零虚假绿灯问责纪律。
- **第五重 — 未写之章（`NORMATIVE COVENANT`）：** 反转保真测试，从 100% 复刻过去转为在下一轮循环执笔更安全的轨迹。

## 04 · 科研合作与审计范围（`#collaborate`）

- **联合硅片与形式化验证基准 (01 // BENCHMARKS):** 共建裸金属 Hopper/Blackwell 算子基准套件与 Lean 4 (--trust=0) 形式化验证任务，并公开发布可复现的 SHA-256 验证回执。
- **算力资助与裸金属硬件支持 (02 // COMPUTE):** 直接提供 H100/H200/SM100 裸金属算力或专用 CPU 形式化验证集群，支持公开实证研究档案与上游 SGLang 算子贡献。
- **外部红队对抗与验证器审计 (03 // RED-TEAM):** 针对分权评估器、Pure-Rust 验证卡匣与可靠性边界开展对抗压力测试，欢迎通过负责任披露渠道提交安全报告。
- **实验室边界 (`1 · 6 · 1`):** 坚持 1 · 6 · 1 精干实验室拓扑 — 不扩招常规人力，不承接通用定制外包咨询。 科研与投资联系：`hello@nohumanlab.com` · 安全披露（RFC 9116）：`security@nohumanlab.com`。

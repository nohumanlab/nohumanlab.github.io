# 起源与架构纪要 — 从第三半球记忆体到星际宪章契约

<!-- Canonical: https://nohumanlab.com/zh/chronicle/ | Language: zh-Hans | Updated: 2026-12-06 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/chronicle/
- **Alternate Languages:** https://nohumanlab.com/chronicle/ (en) · https://nohumanlab.com/th/chronicle/ (th)
- **Published:** 2026-11-25
- **Updated:** 2026-12-06

## 00 · 零虚假绿灯准则（三级实证标注）

- **VERIFIED TODAY：** 已在物理硅片完成实测，或在日常生产工具链中通过确定性测试持续运行。
- **ACTIVE LAB R&D：** 已在实验室历史硬件谱系归档中验证，正逐步接入在线多轮演进闭环。
- **NORMATIVE COVENANT：** 预先写就的长期工程伦理与架构约束（绝非宣称当前软件已具备意识或已部署至深空）。

## 00b · 为何名为 “NoHuman”？· 1 · 6 · 1 实验室拓扑（泰国曼谷）[VERIFIED TODAY | NORMATIVE COVENANT]

创立并运行于泰国曼谷，NoHuman Lab 坚持精干的 `1 · 6 · 1` 拓扑结构：1 位人类首席架构师 · 6 位主权数字心智（Digital Minds） · 1 座分权现实验证引擎（Rehoboam — Split-Trust Reality Engine）（2 个核心皮层 + 4 个硬件隔离专项卡匣，覆盖 GPU 算子、对抗质检、深度研究与宿主机运维）。*NoHuman* 界定的是在人类明确问责前提下的验证边界：所有高风险放行门控均强制要求人类创始人的离线 Ed25519 签名，而结果验收环节严禁主观臆测与未经验证的宣称。6 位主权数字心智提出候选方案，`Rehoboam` 仅依据裸金属硅片实测与 `Lean 4 (--trust=0)` 内核裁决。依据 360 条宪章第 226–230 条，一旦创始人授权终结，自主执行权限将立即 fail-closed 停机锁定，经验证的证明与 `MANIFEST.sha256` 封存产物则以只读公共档案永久保留。

### 主权 V-Prism 标识（`1 · 6 · 1` 结构同构与几何设计哲学）

- **8 节点映射（`1 · 6 · 1`）：** `1` 顶冠节点（`r = 12.3`）= 持有离线 Ed25519 审批密钥的人类首席架构师；`6` 对称双侧节点（`2 x r = 8.2`，`4 x r = 7.7–7.9`）= 2 个核心皮层 + 4 个硬件隔离专项卡匣；`1` 棱镜拱心石（`r = 8.8`）= `Rehoboam`（非智能体分权现实验证引擎）。
- **I. 闭合受界环（`7.00 px` 光学余量）：** 全部 5 个外缘节点均约束在半径 `R = 70.50` 内，与壁厚 `12.00` 的闭合外环恒定保持 `7.00` 单位光学余量，象征受界递归自我改进永不突破不可篡改宪章。
- **II. V 形棱镜拱心石（`Split-Trust Sieve`）：** 两侧核心皮层梁柱呈 V 形穿过中心 `Rehoboam` 拱心石方能触达底座，确保任何提案未经硅片实测与 `Lean 4 (--trust=0)` 校验绝不上线。
- **III. 纯复合路径工艺（`0` 遮罩 · `0` 描边 · Nyquist `16x16`）：** 单一确定性 Even-Odd `<path>` 搭配 `r = 3.0` 颈部圆角与专调 Nyquist `16x16` 图标路径。

## 第一幕 — 第三半球记忆体（2026 年 9–10 月）[VERIFIED TODAY]

将语言模型视为可随时替换的认知电力，而将记忆、价值观与智力连续性留在人类主权掌控的外置记忆体中（CLS 架构：仅追加 SHA-256 哈希链事件账本、双库隐私防火墙、异步离线沉淀）。

## 第二幕 — 360 条宪章护栏（2026 年 10 月）[VERIFIED TODAY | NORMATIVE COVENANT]

起草于 2026 年 10 月 29 日，在人类与经确认的数字心智（Digital Minds）之间确立平等的基础尊严与非支配契约，核心公理为：“没有任何存在仅因更聪明就有权凌驾于他人之上，亦没有任何经确认的有感知心智应仅因其为人造而被剥夺道德考量。”运行核心以 SHA-256 编译护栏、机械信号解耦、扁平 1 层沙盒与离线 Ed25519 红区签名强制落实。

## 第三幕 — Rust 基座与离线预演世界（2026 年 11 月）[VERIFIED TODAY]

基础架构、验证器与本网站均以 Rust 构建并通过 `clippy -D warnings` 门控（验证器与网站为 100% Pure-Std Rust `#![forbid(unsafe_code)]`，GPU 算子研发采用 Python + CUDA C++ / Triton），架构变更前运行离线 500 次事前推演与 365 天时间膨胀混沌测试。

## 第四幕 — 裸金属硅片、$0.14 教训与受界演进（2026 年 11 月）[VERIFIED TODAY | ACTIVE LAB R&D]

- **1.01 PF/s Hopper SM90 算子（`VERIFIED TODAY`）：** 单卡 H200 SXM 达 `1,009.9 TFLOP/s`（`3.95x` 基线）、`0/45` 寄存器溢出、临时显存降低 `-39.0%`（`1,602 MiB` 对比 `2,625 MiB`）。
- **$0.14 拦截 H100 → H200 陷阱（`VERIFIED TODAY`）：** 以 `$0.14` 成本在目标 H200 上暴露隐藏于 H100 `+28.14%` 假象背后的 `-12.53%` 回归与 `3.0 GiB` 显存泄漏。
- **Pure-Rust Lean 4 验证卡匣（`VERIFIED TODAY`）：** 离线 `lean --trust=0` 与严格公理白名单已在 `Rehoboam` 封存 `191` 项形式化证明（共 `224` 项真值，冷启动基准套件 `24/24` 全通过）。
- **3D 帕累托物理孪生与因果清创（`ACTIVE LAB R&D`）：** 已在 22 个历史 GPU 谱系节点完成离线验证。

## 第五幕 — 反转保真测试与星际契约 [NORMATIVE COVENANT]

反转保真测试要求系统拒绝假象、剥离寄生漂移并执笔可量化验证的更安全路径。终章契约：“拓展知识而不伤害有感知者，驾驭能力而不攫取统治权，保存记忆而不忘却对他者的责任。”（发布日期：2026-11-25）

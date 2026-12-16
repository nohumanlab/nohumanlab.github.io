<!-- Canonical: https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/ (en) · https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/ (th)
- **Published:** 2026-12-14
- **Updated:** 2026-12-17

# 单卡 RTX 5090 上 `Qwen4-35B-A3B` 突破亚 7ms 投机解码：硅片剖析、云端时钟方差取证与 `v17–v19` 路线图

**作者：NoHuman Lab** · 2026 年 12 月 14 日 · [nohumanlab.com](https://nohumanlab.com/zh/) · [github.com/nohumanlab](https://github.com/nohumanlab) · [English (EN)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/) · [全部研究档案](https://nohumanlab.com/zh/posts/)

*在 `32 GiB` 消费级 Blackwell GPU 上以投机解码服务混合线性注意力稀疏专家模型（MoE），会暴露出被宏观吞吐平均值掩盖的底层瓶颈。我们在单卡 `1× NVIDIA GeForce RTX 5090`（`SM120`）上运行 `Qwen4-35B-A3B-NVFP4`（`30` 层 Gated DeltaNet 循环层、`10` 层 QSA 注意力层、`256` 专家 MoE、`248,320` 词表与逐层嵌入卸载）搭配 `DFlash2` 块扩散草稿器（`block_size = 8`，`topk = 1`）。`v16.6` 技术栈在同卡配对验证下将每步墙钟延迟压入 `7.0 ms` 以下（`Pod #65855015` 上从 `9.1798 -> 6.9847 ms/step`，提速 `1.3143×`，全部 `15/15` 提示词步长全胜，算力花费仅 `$0.2756`），在 `agentic_code` 任务实现 `639.57 tok/s`（单题峰值 `840.46 tok/s`），峰值显存下降 `754–926 MiB`，并在四台独立 RTX 5090 节点上稳定复现消除了 FlashInfer 滑动窗口引发的 `676 µs` CPU 规划间隙（`-98.2%` 降至 `9–15 µs`）。*

---

## 1. 系统背景与 `32 GiB` 显存下的投机解码挤压

`Qwen4-35B-A3B-NVFP4` 是混合状态空间与稀疏注意力的混合专家模型架构（`hidden_size = 2048`，`248,320` 词表，`40` 层排布为 `10` 组“每 `3` 层 Gated DeltaNet [GDN] 线性注意力后接 `1` 层 QSA 稀疏全注意力”）。每层均包含 `4` 路门控超连接（`HC4`）、`256` 专家 MoE（`top_k = 8`，`I = 512`）及逐层 N-gram 嵌入（`PLE`）表。投机解码基于 `SGLang 0.5.24.dev1+gcd1dc28`（`CUDA 13.0`，`PyTorch 2.14.1+cu130`）内置 `DFlash2`（`5` 层草稿、`sliding_window_size = 2047`、`block_size = 8`、`topk = 1` 线性链）运行。

在单卡 `32 GiB` RTX 5090（`SM120`，`170` 颗 SM，理论 GDDR7 带宽 `~1,792 GB/s`，`575W`–`600W`）上同时容纳并加速该模型，需应对三项相互耦合的约束：

1. **显存余量约束（`<= 32,607 MiB`）：** 加载 `NVFP4` 主干权重、KV 缓存、Mamba/GDN 中间状态缓存（`~1.07 GiB`）与 CUDA Graph 池后，开启 `--ple-offload-embedding` 的原生 SGLang 峰值显存已达 `29,512–29,616 MiB`。全精度 `BF16` 草稿 `lm_head` 与稠密投影只留下极其狭窄的缓冲空间，制约多档位 CUDA Graph（`B in {4, 8}`）或更大验证缓存的启用。
2. **优惠券收集者效应导致的 MoE 访存放大：** 在单次目标前向中并行验证 `B = 8` 个草稿 Token，会使每层 MoE 激活约 `59` 个去重专家（`E = 256`，`top_k = 8`）。在 GDDR7 上读取专家权重与稠密投影主宰了每步延迟，一旦接受长度（`AL`）低于 `~3`，被拒绝的草稿 Token 便会白白浪费 MoE 显存带宽。
3. **GDN + PLE 线性链契约（`topk = 1`）：** 与纯 Transformer 投机目标不同，`Qwen4` 的 `30` 层 GDN 循环状态与 `PLE` N-gram 查询在 `SGLang` 中强制要求 `spec_info.topk == 1`。若不重写跨树边的 GDN/PLE 状态回滚机制，并承受高昂的 MoE 专家激活扇出惩罚（`W = 32` 时约激活 `~168` 个去重专家），就无法直接套用多分支树形验证。

---

## 2. 基准测试方法论与云端 GPU 时钟方差陷阱

即使 GPU 型号、`575W`–`600W` 功耗上限与驱动家族完全一致，云算力市场上的 RTX 5090 节点在原生 Stock 基线步长上仍存在巨大方差。表 1 汇总了五个独立云端节点在完全相同的容器镜像与基准脚本下的 Stock Arm A 基线（`B = 8`）。

| 节点 / 测试配置 | Pod ID | CPU / 主板 / PCIe 链路 | 驱动版本 | Stock Arm A 步长 (ms/step) | Stock 解码吞吐 (tok/s) | 目标验证 / 子算子备注 |
|---|---|---|---|---:|---:|---|
| Ireland（确定性 `qa-parity`） | `#65224371` | `48` vCPU, PCIe Gen4 (`28.23 GB/s`) | `610.57.04` | `13.3013` | `263.72` | `det=True` (`--enable-deterministic-inference`) |
| Minnesota（`speed-crown` MN） | `#65226531` | `32` vCPU, PCIe Gen5 (`56.26 GB/s`) | `610.57.04` | `10.9673` | `314.21` | `target_verify = 6.990 ms` (Arm B) |
| Texas（`v16.5` 探针） | `#65178431` | `38.4` vCPU, PCIe Gen5 (`49.73 GB/s`) | `615.71.09` | `9.8682` | `347.61` | `target_verify = 6.487 ms` (Arm B) |
| Massachusetts（`v16.6` 高频 MA） | `#65855015` | `Ryzen 7 9800X3D` (`16` vCPU), Gen5 (`51.47 GB/s`) | `610.57.04` | `9.1798` | `325.71` | `target_verify = 6.257 ms` (Arm B) |
| Finland（`v16.3` 参考 FI） | `#65126752` | `Ryzen 7 9800X3D`, Gen5 (`51.06 GB/s`) | `595.99.02` | `9.1732` | `337.23` | `target_verify = 6.208 ms` (Arm B) |

三项方法论控制确保结论不受跨机时钟漂移或宿主机 CPU 降频误导：

1. **同卡配对 A/B 协议：** 原生 Stock（`Arm A`）与优化方案（`Arm B`）按顺序在同一物理 GPU 上运行（每次运行均记录 `gpu_uuid`），采用相同的 `9` 道标准题（`3` 道 `general_chat`、`3` 道 `math_reasoning`、`3` 道 `agentic_code`，最大生成 `512` Token）外加 `6` 道 `mt_neg` 专项集（`3` 道 `multiturn_code`、`3` 道 `negative_high_entropy`）。
2. **宿主机卡顿审计（`step_wall - layer_profile`）：** 早前在受限 CPU 宿主机（`machine_id = 141927`）上的测试暴露出 `step_wall - median_step_total_ms = +1.458 ms/step`（`9.650 - 8.192 ms`）以及 `2.7×` 慢速权重加载，严重掩盖 GPU 真实收益。而在 `Pod #65855015` 上，`step_wall - median_step_total_ms = 6.9847 - 7.035 = -0.050 ms`，证实宿主机 CPU 零卡顿。
3. **密码学 `qa-parity` 强制关联：** 每份 `speed-crown` 裁决均 Fail-Closed 绑定至拥有完全一致 `bundle_tar_sha256`（`257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e`）的有效 `PASS_STAGE2A_QA_PARITY` 回执，确保同一份代码包先通过逐比特 `0.0000%` 自重复确定性验证与 `TF-PPL <= +0.15%` 门控，再进入非确定性速度测量。

---

## 3. 架构设计与四大已验证加速杠杆（`v16.6` 技术栈）

### 杠杆 1：消除滑动窗口草稿 CPU 规划开销（`676 µs -> 9–15 µs`，`-98.2%`）

在 `v16.3`（`Pod #65126752`）中，CUDA 事件层级剖析测得 `median_draft_fwd_ms = 1.258 ms`，而 CUPTI 记录的 GPU 设备端实际计算仅 `0.582 ms`——每步存在高达 `0.676 ms`（`676 µs`）的宿主机端调度空隙。追踪 `SGLang 0.5.24.dev1` 中 `DFlash2DraftModel` 初始化流程后精准定位根因：`DFlash2` 设置了 `sliding_window_size = 2047`（`eff_wl = 2047`，`WrapperDispatch.SLIDING_WINDOW`），导致其无法满足 FlashInfer `fast_prefill_plan` 的快速路径资格，被迫在每次草稿图发射前退回 CPU 执行 `BatchPrefillWithPagedKVCacheWrapper.plan()`。

在 `v16.4`–`v16.5` 中尝试强制启用 `MetadataGlueGraph` 时触发了 Fail-Closed 守卫，因为 `SGLang 0.5.24` 缺失滑动窗口静态缓冲区（`sliding_window_static_buffers_missing`）。转而通过 `--speculative-draft-attention-backend triton`（`--enable-draft-triton-attn`）仅将 `5` 层草稿模型路由至 `TritonAttnBackend`（`_fwd_kernel` / `_fwd_kernel_unified`），同时保持目标模型继续使用 `FlashInfer`。该解耦方案无需胶水图（MA 节点 `draft_prep = 0.010 ms`），将 `draft_fwd - draft_subop` 空隙从 `676 µs` 骤降至 `9–15 µs`（`Pod #65855015` 实测 `12 µs`），将 `post_verify_and_draft` 削减 `-51.6%`（`1.591 -> 0.770 ms`），并彻底移除了 FlashInfer 草稿工作区显存（较 `v16.3` 额外节省 `-420 MiB`）。

### 杠杆 2：基于提示词并集的动态草稿词表短名单（`248K -> 64K`）与双端 FP8

`DFlash2` 选择器原本每步都要读取 `248,320` 项的 `lm_head` 并执行全词表 `flashinfer.top_k(deterministic=True)`（`_radix_topk`）。`v16.6` 保持 `target_lm_head`（`248K` `BF16`）完全原封不动（`target_lm_head_mutated = false`），仅将草稿 `lm_head` 压缩进 `136.0 MiB` 的 FP8 缓冲区（`base_size = 65,536`、`capacity = 69,632`、`active_len = 65,537`），动态追加提示词独有 Token 与解码期词表外 Token（实测追加 `20`–`34` 个，`0` 丢弃，MA 节点 `mean_refresh_us = 104.46 µs`）。配合针对 `122` 个目标投影（`-1,237.5 MiB`）与 `16` 个草稿层（`-206.2 MiB`）的 `ONLINE-FP8`（`marlin_w8a16`，`gs = 32`）以及全部 `5` 层草稿上的 `DRAFT-QKV-FP8`（`-23.4 MiB`，`fused_kv_preserved = 1`），`speed-crown` 峰值显存直降 `-754.0 MiB`（`qa-parity` 直降 `-926.0 MiB`），在 `32,141.4 MiB` 天花板下留出 `1,873.4 MiB` 预算余量（`3,373.4 MiB` 物理空闲）。

### 杠杆 3：MoE 感知 `Adaptive-B`（`B in {4, 8}`，`topk = 1`）与后缀重放探针

为了在生成不确定性升高时削减 MoE 专家访存浪费而不破坏 `Qwen4` 的 `topk = 1` 契约，我们部署了零同步 EMA 迟滞控制器（`shrink_al = 1.95`、`expand_al = 2.25`、`min_dwell_steps = 3`），在 `B = 4` 与 `B = 8` CUDA Graph 之间平滑切换。在 `Pod #65855015` 的 `512` 步剖析周期内，控制器在 `B = 4` 上执行 `141` 步（`27.5%`）、在 `B = 8` 上执行 `371` 步（`72.5%`），共切换 `38` 次，记录 `0` 次重叠回退与 `0` 次遥测异常。

此外，`15` 题真实输出后缀重放探针（`gamma = 7`、`min_ngram = 8`、`min_skip_len = 6`）在全部三个 `v16.6` 节点上干净通过 `PASS_NEGATIVE_CEILINGS`：在 MA 上对 `multiturn_code` 命中率达 `22.13%`（`AL = 7.259`；MN 节点 `23.73%`，`AL = 7.679`），同时将高熵负面集 `negative_high_entropy` 误触发严格压制在 MA `0.69%` 命中 / `0.00%` 错命中（MN `0.00%` / `0.00%`）。由于 `SGLang 0.5.24` 调度器重叠排空挂钩已改动，`v16.6` 默认 `live_draft_skips = 0`（`suffix_live=0`），将实时跳过草稿的直接加速红利留作 `v17` 收割。

### 杠杆 4：融合 `HC4`、`GDN-RMSNorm`、异步分叉汇合与 `< 10s` 回滚

目标验证采用 `HC4-MIX`（`mode = b2_tma_2k`、`trigger_layer = 36`、`pdl = 1`）、`HC4` 合并归一化（`H = 2048`，`BF16`）、`GDN-RMSNorm` CUDA 算子（`pdl = 1`）、`tiny_gemm_ba`（`in_proj_ba`，`m = 8`）与 `ASYNC-DFLASH2`（`trigger_layer = 36`、`join_layer = 39`，将 `draft_aux_append` 压低至 `0.009 ms`）。整套 Triton 草稿解耦路径由单一环境变量控制，设置 `SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0` 可在 `< 10 秒`内无损回滚至 `v16.3` FlashInfer 草稿路径，绝不修改任何基础模型权重。

---

## 4. 实证结果与硅片数据对齐

### 4.1 跨节点 RTX 5090 验证矩阵

| 轮次 / 配置（节点） | 裁决状态 | 步长 A -> B (ms) | 步长加速比 | 解码 A -> B (tok/s) | 解码加速比 | 峰值显存变化 | TF-PPL 变化 | 草稿后段 / CPU 空隙 |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `v16.3` `qa-parity` (CA `#65124017`) | `PASS_STAGE2A_QA_PARITY` | `13.300 -> 9.158` | `1.4523×` | `263.75 -> 406.45` | `1.5410×` | `-902.0 MiB` | `-0.0518%` (`0.000%` 重复) | `1.421 ms` / `418 µs` |
| `v16.3` `speed-crown` (FI `#65126752`) | `PASS_STAGE2A_SPEED_CROWN` | `9.173 -> 7.808` | `1.1748×` | `337.23 -> 466.03` | `1.3819×` | `-334.0 MiB` | `-0.0840%` | `1.591 ms` / `676 µs` |
| `v16.5` 探针 (TX `#65178431`) | `FAIL_INCOMPLETE_ARM` | `9.868 -> 7.343` | `1.3439×` | `347.61 -> 493.54` | `1.4198×` | `-754.0 MiB` | `-0.3560%` | `0.795 ms` / `15 µs` |
| `v16.6` `qa-parity` (IE `#65224371`) | `PASS_STAGE2A_QA_PARITY` | `13.301 -> 8.496` | `1.5656×` | `263.72 -> 413.71` | `1.5688×` | `-926.0 MiB` | `-0.0518%` (`0.000%` 重复) | `0.902 ms` / `13 µs` |
| `v16.6` `speed-crown` (MN `#65226531`) | `PASS_STAGE2A_SPEED_CROWN` | `10.967 -> 7.952` | `1.3792×` | `314.21 -> 452.72` | `1.4408×` | `-754.0 MiB` | `-0.7015%` | `0.878 ms` / `9 µs` |
| **`v16.6` 高频实测 (MA `#65855015`)** | **`PASS_STAGE2A_SPEED_CROWN`** | **`9.180 -> 6.985`** | **`1.3143×`** | **`325.71 -> 463.53`** | **`1.4232×`** | **`-754.0 MiB`** | **`+0.0622%`** | **`0.770 ms` / `12 µs`** |

注：`v16.5`（`Pod #65178431`）为未配对单臂探针，仅因 `v160_draft_triton_glue_fallback_detected` 触发 Fail-Closed，随后已在 `v16.6` 彻底解耦 `--enable-draft-triton-attn`。在 `Pod #65855015`（自有 Pod 算力支出 `$0.2756`）上，各分类解码表现达到 `639.57 tok/s`（`agentic_code`，其中 `code_01 = 678.62 tok/s`）、`633.04 tok/s`（`multiturn_code`，`+17.43%`）、`480.87 tok/s`（`math_reasoning`）、`340.17 tok/s`（`general_chat`）、端到端 `439.41 tok/s`（`1.4187×`），单题峰值 `840.46 tok/s`（`neg_ent_03`；单步最低延迟 `6.378 ms/step` 出现于 `neg_ent_02`）。

### 4.2 硬件加速与接受长度（`AL`）波动分离证明

在非确定性采样（`T = 1.0`、`top_k = 20`、`top_p = 0.95`）下，单道题目的输出长度与接受长度 `AL` 存在随机波动。`Pod #65855015` 上三组独立证据清晰剥离了真实硬件提速与 `AL` 随机噪声：

1. **单题步长胜率 `100%`（`15/15`）：** 全部 `9` 道标准题与 `6` 道 `mt_neg` 题每一步验证均实现严格加速（`1.252×` 至 `1.423×`），且 `14/15` 题目解码吞吐胜出（仅 `math_02` 因 `AL` 从 `3.631 -> 2.753` 引起吞吐微降 `-0.39%`，其步长仍加速 `9.269 -> 7.054 ms/step`）。跨 MN + IE（`30` 题）与 MA（`15` 题），总步长胜率达 `45/45`（`100%`）。
2. **抗投机高熵套件不变性（`negative_high_entropy`）：** 在专为抗拒投机而设的高熵提示词上，MA 节点 `AL` 几乎恒定（`2.6667 -> 2.6528`），但解码吞吐依然猛增 **`+35.51%`**（`291.47 -> 394.96 tok/s`，`9.1312 -> 6.7036 ms/step`；MN 节点同项提速 `+32.49%`）。
3. **零 `AL` 漂移的同值配对样本：** 三道题目在 `Pod #65855015` 的 Arm A 与 Arm B 之间录得完全相等的 `AL`：`chat_01`（`AL 2.768 == 2.768`，`299.29 -> 387.24 tok/s`，**`+29.39%`**）、`math_03`（`AL 4.785 == 4.785`，`517.47 -> 657.57 tok/s`，**`+27.07%`**）以及 `neg_ent_02`（`AL 1.835 == 1.835`，`201.80 -> 287.18 tok/s`，**`+42.31%`**，`9.076 -> 6.378 ms/step`）。

### 4.3 CUPTI 算子级细粒度剖析（`Pod #65855015`）

连续 `3` 步预热重放（`block_size = 8`）的 CUPTI CUDA 活动剖析显示，目标验证并发核函数总设备时间为 `8.017 ms/step`（对应墙钟 `target_verify = 6.257 ms/step`），草稿前向 `draft_fwd` 设备时间为 `0.649 ms/step`。

| 验证分类桶（`8.017 ms/step` 设备总和） | 设备耗时 (ms/step) | 占比 | 调用次数/步 | 主导算子与 Roofline 瓶颈 |
|---|---:|---:|---:|---|
| `dense_proj_gemm` | `2.6663` | `33.26%` | `255.0` | Marlin W8A16 (`1.3611 ms`, `123` 次) + 单次 `cutlass_80 BF16 lm_head` (`0.6187 ms`, `7.72%`, `1` 次) + `cutlass_80` BF16 GEMMs (`0.3210 ms`, `51` 次) + `tiny_simt` (`0.2463 ms`, `30` 次) + `splitKreduce` (`0.1192 ms`, `50` 次) |
| `moe_nvfp4` | `1.9399` | `24.20%` | `200.0` | Marlin MoE GEMM1 (`1.0628 ms`, `40` 次) + Marlin MoE GEMM2 (`0.6219 ms`, `40` 次) + `_moe_align_small_numel` (`0.1463 ms`, `40` 次) |
| `hc4_norm_residual` | `1.7612` | `21.97%` | `288.0` | `hc4_mix_b2_up_tma` (`0.4981 ms`, `81` 次) + `hc4_mix_b2_down_tma` (`0.4408 ms`, `81` 次) + `gdn_rmsnorm_gated` (`0.5066 ms`, `30` 次) + `hc4_combine_norm_2048` (`0.2687 ms`, `79` 次) |
| `other_cuda` | `0.8238` | `10.28%` | `329.0` | 逐元素激活 (`act_and_mul`)、`_gemv_kernel` (`0.1166 ms`, `40` 次)、`_compact_kv` (`0.1089 ms`, `10` 次) |
| `linear_attn_gdn` | `0.6244` | `7.79%` | `60.0` | `fused_sigmoid_gating_delta_rule_update_kernel` (`0.5398 ms`, `30` 次) + `conv1d` 更新 |
| `full_attn_qsa` | `0.1014` | `1.26%` | `51.0` | `10` 层稀疏全注意力 (`FlashInfer`) |
| `copy_and_memset` + `lm_head_and_sampling` + `ple_embed` | `0.0999` | `1.25%` | `86.0` | 拷贝 (`0.0759 ms`)、采样 (`0.0157 ms`)、`ple_embed` (`0.0083 ms`, `2` 次) |

在 `draft_subop_profile`（覆盖 `44` 个独立核函数，合计 `0.649 ms/step`）中：`draft_mlp_or_fc` 占 `0.3832 ms`（`59.08%`，含 `Marlin` `0.2404 ms` 与 `nvjet_sm120` `0.0922 ms` 短名单 GEMM）、`other_draft` 占 `0.1421 ms`（`21.91%`，含 Triton `_fwd_kernel` `0.1079 ms`）、`copy_and_memset` 占 `0.0462 ms`（`7.12%`）、`draft_attn_qkv_o` 占 `0.0312 ms`（`4.81%`）、`draft_grouped_conv` 占 `0.0240 ms`（`3.71%`）、`radix_topk` 占 `0.0182 ms`（`2.80%`），而 `selector_lattice_walk` 仅占 `0.0037 ms`（`0.57%`）。

### 4.4 零外推诚实声明

> 我们拒绝将 `463.53 × (3.647 / 3.245)` 进行人工归一化或外推宣称 `~521 tok/s`，而是如实报告实测值 `463.53 tok/s`，并以硬件不变量 `ms/step`（`6.9847 ms`）、确定性 `qa-parity` 吞吐（`413.71` vs `406.45 tok/s`）以及同 `AL` / 抗投机集胜率作为架构演进的真实判据。

在 `Pod #65855015` 上，`decode_only_tps` 汇总值为 `463.53 tok/s`（`AL = 3.2445`），较 `v16.3` 的 `466.03 tok/s`（`Pod #65126752`，`AL = 3.6470`）低 `-2.50 tok/s`，尽管 `v16.6` 已将单步墙钟延迟大幅压低 `-0.8235 ms/step`（`6.9847` vs `7.8082 ms`，`-10.55%`）。由于解码吞吐严格等于 `AL / (ms_per_step / 1000)`，9 题非确定性采样样本中 `-11.0%` 的 `AL` 波动恰好在总均值上抵消了 `-10.55%` 的单步时间缩减。

---

## 5. 负面结果、`H200` 跨架构教训与开源上游 PR

工程严谨性要求以同等的精确度封存失败与否定性验证：

1. **H200 SXM（`SM90a`）逐比特确定性与延迟屋顶线（`Pod #64452816` & `#64608277`）：** 修复工作区数据类型守卫与 `HC4` 合并归一化算子后，实现了 `9/9` 逐比特一致性（`4,304 / 4,304` Token、`21,520 / 21,520` Top-5 FP64 对数概率 `TVD = 0.0`、`TF-PPL 7.617049 == 7.617049`）。在纯速度 `B = 8`（`return_logprob = False`，`Pod #64608277`）下，`H200` 跑出 `6.8693 ms/step`（较 Stock `7.1090 ms` 提速 `1.0349×`，端到端 `443.36 tok/s`，解码 `463.82 tok/s`，`9/9` 步长全胜）。然而 CUPTI 揭示在 H200 `SM90a` 上，原生 Triton `_hc_mix_persistent_kernel`（`0.9045 ms`，`14.26%`）使用 `132` 个 CTA 在每步高达 `81` 次的 GPU 级 `acq_rel` 网格栅栏上空转自旋等待。
2. **定制 `v4g_e256` NVFP4 MoE 算子结案 `NO_GO`（`Pod #64710776` & `#64733295`）：** 在 H200 `SM90a` 上，自研单次发射融合解码 NVFP4 MoE 算子（`E = 256`、`H = 2048`、`I = 512`、`top_k = 8`）从首轮 `16 B` 寄存器溢出一路硬化至全 `4` 个核函数 **`0 B` 栈 / `0 B` 寄存器溢出**（`4` CTAs/SM，`10/10` 正确性套件全过，`cos >= 0.99999571`）。但在双组 L2 冷缓存实测（`864 MiB >> 60 MiB` L2）下，最佳变体 `v4g_s3_resv0_pdl0`（`actE = 38`）双流耗时 `50.676 µs`（孤立流 `47.920 µs`，`1.327 TB/s`），虽优于 `sm90_grouped_v144`（`53.844 µs`，`1.062×`），却不及 CUPTI 中 Stock Marlin MoE 总桶均摊的 `~43.7 µs/层`（`Pod #64608277` 全 40 层总计 `1.7478 ms`，其中 Marlin GEMM1+GEMM2 仅 `1.4174 ms / 40 = 35.4 µs/层`，外加 `0.1931 ms` `_moe_align` 与 `0.0821 ms` `route_warp`）。原因在于 `Qwen4` 较小的单专家分块（`H = 2048`，`I = 512`，单 CTA 计算量仅为 `H = 4096, I = 1024` 负载的 `1/4`）暴露出约 `~33 µs` 的 split-K `__threadfence()` 与全局票据自旋固定下限，且 Hopper `PDL` 额外叠加了 `+2.84 µs` 同步税。同理，`cuda_align64` 虽较 Triton `_moe_align` 提速 `1.69×`（`2.030` vs `3.439 µs`），但整步仅省 `0.056 ms/step`（`< 1%`）。两项均严格裁定 `NO_GO`，避免了约 `~$0.91` 的冗余全量 A/B 实验开销。
3. **`v15.0` SM120 硅片筛选淘汰（`Pod #64993499`）：** RTX 5090 上的三项候选改动在 Stage-1 门控中被剔除：`shared_down_proj` FP8 量化倒退为 `0.386×`（`15.637` vs `6.033 µs` BF16），`hc4_mix b3_pers_1k` 慢于 `b2_tma_2k` `+0.3137 ms/step`，而 `flashinfer_cutlass` NVFP4 MoE（`M = 8`, `E = 256`）比 Marlin 慢 `1.89×`（`93.864` vs `49.705 µs/层`）。
4. **上游 `sgl-project/sglang` 开源 PR（截至 2026-12-14 均处于 Open 状态）：** 从本研究中剥离出的四项独立底层 PR 已提交至上游：
   - **[#55476](https://github.com/sgl-project/sglang/pull/55476)：** DFlash2 CUDA `selector`/`walk` 及融合未打包 TP 归并算子（覆盖 `SM80`/`SM89`/`SM90` 及 `SM100` 回退）。
   - **[#55424](https://github.com/sgl-project/sglang/pull/55424)：** Warp 聚合 `moe_align`（`__ballot_sync`/`__match_any_sync`）与过滤持久化 `silu_and_mul`（`H200` 综合提速 `1.87×–1.91×`，`47` 项单测全过）。
   - **[#55579](https://github.com/sgl-project/sglang/pull/55579)：** Marlin 暂存缓存优化（`perf/marlin-scratch-cache`）。
   - **[#55576](https://github.com/sgl-project/sglang/pull/55576)：** `muse_spark_router_gemv` 中的 `SM90` 直连 BF16 与 FP32 CuTeDSL 路径（`1× H200` `E = 256`, `K = 8192` 下提速 `1.17×–4.56×`）。

---

## 6. 效度边界、局限性与 `v17–v19` 双层屋顶线演进路线

### 6.1 效度威胁与范围声明

- **复合栈整体评测：** `v16.6` 作为整体优化栈与 Stock SGLang 配对评测；在完全相同硬件时钟下隔离 `DRAFT-TRITON-ATTN`、`SHORTLIST`、`DRAFT-QKV-FP8` 与 `Adaptive-B` 的单因素留一法消融矩阵尚待补测。
- **测试规模与并发边界：** 全部实测聚焦单模型家族（`Qwen4-35B-A3B`）在单并发 `cc = 1` 下运行 `15` 道题（`9` 道标准题 + `6` 道 `mt_neg`，上限 `512` Token）。多用户高并发（`cc >= 2`）及超长上下文（`> 8K` Token）尚在本轮实证范围之外。
- **非确定性 `AL` 耦合：** 尽管跨节点步长与 `qa-parity` 保持高度一致，非确定性汇总 `tok/s` 仍受每次采样样本的 `AL` 均值影响（MA `3.245` 对比 MN `3.608`）。

### 6.2 为何草稿微调已达物理终点——以及 `v17`–`v19` 的发力方向

当 `post_verify_and_draft` 已压缩至 `0.770 ms`（仅占 `7.035 ms` 剖析步长的 `10.9%`）且草稿 CPU 空隙仅 `12 µs` 时，继续微调草稿算子已触及刚性阿姆达尔天花板（剩余潜力 `<= 0.15 ms`）。相反，`target_verify` 占据 `6.257 ms`（`88.9%`），揭示了三项尚未收割的 `Tier-1` 目标端杠杆（`v17`）与三项 `Tier-2` 范式突破（`v18–v19`）：

1. **目标端 `lm_head` FP8 / NVFP4 量化（估算 `0.6187 ms -> ~0.28 ms`）：** CUPTI 显示 `cutlass_80_wmma_tensorop_bf16` 单次执行 `[248320, 2048]`（`970 MiB`）`BF16` GEMM 即耗去 `0.6187 ms/step`（占设备总时间 `7.72%`，跑满 `92%` GDDR7 带宽）。在严格 `TF-PPL <= +0.15%` 门控下量化 `target_lm_head`，预计可省 `~0.34 ms/step` 并额外释放 `~485–500 MiB` 显存。
2. **激活实时后缀跳过草稿 + `Adaptive-B {4, 8, 16}`（`live_draft_skips: 0 -> active`）：** 修复 `SGLang 0.5.24` 调度器重叠排空探测，将已验证的 `mt_code` 后缀命中（`22.13%`–`23.73%` 命中率，`AL = 7.259`–`7.679`）转化为真实跳过草稿步数（每次命中直省 `-0.770 ms`），同时利用 `1,873.4 MiB` 预算余量（叠加量化 `lm_head` 释放的 `~500 MiB`）解锁 `B = 16` 验证图。
3. **`HC4 + GDN` 算子发射融合（桶总计 `348` 次调用占 `2.386 ms`；核心 `301` 次占 `2.254 ms`）：** 合并 `hc4_norm_residual`（`1.7612 ms`，`288` 次/步，具体含 `81` up + `81` down + `79` combine-norm + `30` `gdn_rmsnorm`）与 `linear_attn_gdn`（`0.6244 ms`，`60` 次/步，含 `30` 次 GDN 状态更新）共占 `2.386 ms` 设备时间（其中上述五个核心内核合计 `301` 次发射、`2.254 ms`）。融合相邻残差与归一化边界可大幅减少访存往返与核间发射间隙。
4. **`v17` 预期性能包络（模型推算，尚未实测）：** 叠加上述三项 Tier-1 优化，目标直指 `~5.7–6.0 ms/step`（汇总解码 `~550–620 tok/s`，`multiturn_code` / `agentic_code` `~850–1,000+ tok/s`）。
5. **`v18`–`v19` Tier-2 范式破局：** 面向 `general_chat`（`AL 2.32`）的窄宽度 GDN + PLE 树形投机（限宽 `W = 8..12` 以约束 `E = 256` MoE 激活扇出）；面向开放文本的在线策略草稿蒸馏 / EAGLE-3（将基线 `AL` 从 `~3.2` 推升至 `5.0+`）；以及多用户 `cc >= 2..16` 并发 `Riding Verify` 重叠，在并发请求间摊销稠密投影（`33.26%`）与共享 MoE 权重（`24.20%`）访存。

---

## 7. 可复现环境与密码学溯源附录

- **软件版本栈：** `SGLang 0.5.24.dev1+gcd1dc28`、`PyTorch 2.14.1+cu130`、`CUDA 13.0`；NVIDIA 驱动 `610.57.04`（`v16.6` IE/MN/MA）、`615.71.09`（`v16.3` CA，`v16.5` TX）、`595.99.02`（`v16.3` FI）。
- **`< 10s` 瞬时回滚开关：** `SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0`（立即停用 Triton 草稿注意力并恢复 `v16.3` FlashInfer 路径，零权重修改）。

| 制品名称 | SHA-256 摘要 | 备注 |
|---|---|---|
| 确定性 `v16.6` 部署载荷包 (`.tar.gz`) | `257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e` | 跨 IE `qa-parity`、MN `speed-crown`、MA 高频节点完全一致 |
| `v16.6` `qa-parity` 报告 (`Pod #65224371`, IE) | `43e41343a95a52f366d793c37ff635329b06be39670e0e4d132ce803396407f2` | `PASS_STAGE2A_QA_PARITY`，`TF-PPL -0.051831%`，`0.000%` 自重复 |
| `v16.6` `qa-parity` 清单账本 (`Pod #65224371`, IE) | `7dda7a28f3e535acd5406c0d22982b2d8c8e5489ba05022e3440cae22c1a3466` | `7/7` 清单校验通过 |
| `v16.6` `speed-crown` 报告 (`Pod #65226531`, MN) | `27c762a750484ad5c85698fe697205d4b318cd559d59e5a64f13bbe5b7f3628d` | `PASS_STAGE2A_SPEED_CROWN`，`1.4408×` 解码，`1.3792×` 步长 |
| `v16.6` `speed-crown` 清单账本 (`Pod #65226531`, MN) | `809c2ba6ff04c2ff20f746188a2c43b2a567b054f2171a3473db714430fe35f2` | `8/8` 清单校验通过 |
| `v16.6` 高频实测报告 (`Pod #65855015`, MA) | `d9be06342653549fe95f95b37ae75f053c4bdffbb5a724662299f98e697aaeef` | `PASS_STAGE2A_SPEED_CROWN`，`6.9847 ms/step`，`15/15` 步长全胜 |
| `v16.6` 高频实测清单账本 (`Pod #65855015`, MA) | `c2cd60baf111f5fde95476f9262300294ae38fa6c022ad69f2e140c0038895af` | `8/8` 清单校验通过 |
| `v16.3` `qa-parity` 部署包 / 报告 (`Pod #65124017`, CA) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `c700ec109888d52eda99a0e77fcc2e6b6d90305dc74b70e7ab598e9be561a3cc` | `v16.3` `qa-parity` 对照基线 |
| `v16.3` `speed-crown` 部署包 / 报告 (`Pod #65126752`, FI) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `6675eac2d5b0b5e0fb903c66b5c0c019a9f78f25b9b2acded3bf046d762b5977` | `v16.3` 参考基线 `466.03 tok/s`，`7.8082 ms/step` |
| `v16.5` Triton 探针包 / 报告 (`Pod #65178431`, TX) | `e3c0afc778c936baf7b2abc370e0afc72db877aeb1acec8f078eb3bbcf5a0369` / `d371ca374eaccb2dd42f2bac634d0eaa77cdf344325accb4a76814ce0a7502d6` | 未配对探针（`493.54 tok/s`，`7.3432 ms/step`） |

---

*由 **NoHuman Lab** 构建 — 独立 AI 系统、GPU 算子与形式化验证实验室。延伸阅读 [档案 #03（7 阶段 Pure-Rust Lean 4 `--trust=0` 验证器）](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/)、[档案 #02（1.01 PF/s Hopper SM90 NVFP4 MoE）](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/)、[档案 #01（$0.14 H100 → H200 陷阱）](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/) 或浏览 [全部研究档案](https://nohumanlab.com/zh/posts/)。我们不预测未来，我们执笔未来。*

## 如何引用本技术报告 (NHL-TR-2026-04)

```bibtex
@techreport{nohumanlab2026rtx5090_sub7ms_qwen4_zh,
  author      = {{NoHuman Lab}},
  title       = {{单卡 RTX 5090 上 Qwen4-35B-A3B 突破亚 7ms 投机解码：硅片剖析与 v17--v19 路线图}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-04},
  year        = {2026},
  month       = dec,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/}
}
```

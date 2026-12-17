# 研究档案与实证复盘总览 | NoHuman Lab

<!-- Canonical: https://nohumanlab.com/zh/posts/ | Language: zh-Hans | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/zh/posts/
- **Alternate Languages:** https://nohumanlab.com/posts/ (en) · https://nohumanlab.com/th/posts/ (th)
- **Updated:** 2026-12-17

> NoHuman Lab 裸金属 GPU 算子专论、分权拦截复盘与形式化验证研究合集，附带纯净 Markdown 镜像与 SHA-256 校验。

## 已发布研究档案（共 8 篇）

### #2026-08 · 2026 泰国与东南亚开源大语言模型分词器健康指数（40 款锁定模型，$0.00 GPU） (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-17-sea-thai-llm-tokenizer-index-2026-th/
- **摘要：** 零 GPU 离线审计 40 款锁定版本的 Hugging Face 开源模型（+4 诚实跳过）：仅 6 款达 100.00% 泰语可达，10 款泰语模型逐字节复用 Qwen3-4B（aeb13307，61.42% 不可达），5 款 248K 模型封死 64.31% 泰语与 48.30% 缅甸语。

### #2026-07 · Typhoon 2.1 泰语词表合规审计、VISAI 确定性 ASR 对齐与受限联合 PoC 验证框架 (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-17-typhoon21-thai-ai-verification-and-asr-th/
- **摘要：** 端到端审计 scb10x/typhoon2.1-gemma3-4b（2,177/2,177 泰语词元 100% 激活、零死行、全 10 种文字 0.00% 不可达对比 Qwen \p{M} 截断）、Pure-Rust VISAI 泰语 ASR 对齐（40 模型、W-CER 最大偏差 0.0050%、~0.58 s）与四大洁净室 Co-PoC 轨道。

### #2026-06 · 预注册五门控防伪发现药物重定位与孟德尔罕见病 3D 结构精修（IN-SILICO ONLY） (2026-12-17)

- **HTML:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-17-cs-eureka-anti-false-discovery-repurposing-th/
- **摘要：** Pure-Rust 五门控系统剥离 97.1% OpenTargets 泄漏行（25,694/26,461），将诱饵中位数压缩 2.4x（0/96 FPR，q_BH=0.0016），并结合 0.9194 AUROC 3D 校准（$0.0526）与 16/16 OpenMM 弛豫（$0.00）及 PED 8.4 安全门控。

### #2026-05 · \p{M} 盲区：缺失一个 Unicode 字符类如何冻结开源大模型 61% 的泰语词表 (2026-12-16)

- **HTML:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-16-pm-blind-spot-weight-forensics-th/
- **摘要：** 零 GPU 纯 Rust 审计 14 款开源词表 × 11 种文字系统与 5 个 SafeTensors 检查点：pre_tokenizer.Split 缺失 \p{M} 截断 1,578 个泰语词元（61.38%），与共线死行（cos >= 0.985）形成 1:1 映射，并验证 WeightSeal Tier A1 零漂移清除。

### #2026-04 · 单卡 RTX 5090 上 Qwen4-35B-A3B 突破亚 7ms 投机解码：硅片剖析与 v17–v19 路线图 (2026-12-14)

- **HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/
- **摘要：** 单卡 RTX 5090 同卡配对 A/B 将每步墙钟压至 6.985 ms/step（1.314×，代码 639.57 tok/s，显存 -754 至 -926 MiB），在四台独立节点复现消除 676 µs FlashInfer CPU 间隙（-98.2%），并附 H200 NO_GO 教训与 CUPTI v17–v19 路线图。

### #2026-03 · 封堵 Lean 4 证明作弊：深入 7 阶段 Fail-Closed Pure-Rust --trust=0 验证器 (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier-th/
- **摘要：** 剖析为何 Lean 退出码 0 绝不等于真实证明，7 阶段 Fail-Closed 流水线（O_NOFOLLOW、词法分析器、i128 证伪器、prlimit、128 位随机测试壳、--trust=0）如何拦截 10/10 漏洞，以及 24/24 实测遥测。

### #2026-02 · 在 Hopper SM90 NVFP4 MoE 上突破 1.01 PF/s —— 并破解 E4M3FN 巨幅激活沉降挤压 (2026-12-03)

- **HTML:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/
- **摘要：** 深入剖析 Hopper FP8 WGMMA 如何超越 H200 989.4 TF BF16 峰值（3.95× Marlin，0/45 溢出），逐 Token W4A8 在 8192× 沉降下为何引发 +1.481% PPL 漂移，以及子行级缩放如何通过 <=1.25% 跨语料精度门控。

### #2026-01 · 结果门控如何以 $0.14 识破 H100 +28% → H200 -12.5% 跨卡陷阱 (2026-11-24)

- **HTML:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/
- **Markdown:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/index.md
- **English (EN):** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/
- **ภาษาไทย (TH):** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/
- **摘要：** 通过 cuobjdump 取证拆解 H100→H200 跨硅片反转、-39% CUDA Graph 临时显存收敛，以及目标硅片门控为何能杜绝静默回归。


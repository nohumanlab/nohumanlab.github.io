<!-- Canonical: https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/ | Language: en | Updated: 2026-12-17 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/ (th) · https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/ (zh-Hans)
- **Published:** 2026-12-14
- **Updated:** 2026-12-17

# Sub-7ms Speculative Decoding for `Qwen4-35B-A3B` on a Single RTX 5090: Silicon Dissection, Cloud Variance Forensics & `v17–v19` Roadmap

**By NoHuman Lab** · December 14, 2026 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab](https://github.com/nohumanlab) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-th/) · [简体中文 (ZH)](https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b-zh/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*Serving hybrid linear-attention Mixture-of-Experts models with speculative decoding on a `32 GiB` consumer Blackwell GPU exposes bottlenecks hidden in aggregate throughput counters. Running `Qwen4-35B-A3B-NVFP4` (`30` Gated DeltaNet layers, `10` QSA attention layers, `256` MoE experts, `248,320` vocabulary, and Per-Layer Embedding offloading) paired with `DFlash2` (`block_size = 8`, `topk = 1`) on `1× NVIDIA GeForce RTX 5090` (`SM120`), our `v16.6` stack cuts median per-step wall latency below `7.0 ms` under paired same-GPU validation (`9.1798 -> 6.9847 ms/step`, `1.3143×` speedup, `15/15` prompt step wins on `Pod #65855015` at `$0.2756` compute), peaks at `639.57 tok/s` on `agentic_code` (`840.46 tok/s` single-prompt decode), cuts peak VRAM by `754–926 MiB`, and eliminates a `676 µs` FlashInfer sliding-window CPU planning gap (`-98.2%` down to `9–15 µs`) replicated across four independent RTX 5090 hosts.*

---

## 1. System Context and the `32 GiB` Speculative Decoding Squeeze

`Qwen4-35B-A3B-NVFP4` is a hybrid state-space and attention Mixture-of-Experts architecture (`hidden_size = 2048`, `248,320` vocabulary, `40` layers arranged as `10` blocks of `3` Gated DeltaNet [GDN] linear-attention layers followed by `1` QSA sparse full-attention layer). Each layer incorporates `4`-stream gated hyper-connections (`HC4`), a `256`-expert MoE (`top_k = 8`, `I = 512`), and a Per-Layer N-gram Embedding (`PLE`) table. Speculative execution runs via `DFlash2` (`5` draft layers, `sliding_window_size = 2047`, `block_size = 8`, `topk = 1` linear chain) inside `SGLang 0.5.24.dev1+gcd1dc28` (`CUDA 13.0`, `PyTorch 2.14.1+cu130`).

Fitting and accelerating this model on a single `32 GiB` RTX 5090 (`SM120`, `170` SMs, `~1,792 GB/s` theoretical GDDR7 bandwidth, `575W`–`600W`) creates three interacting constraints:

1. **VRAM Headroom Constraint (`<= 32,607 MiB`):** With `NVFP4` backbone weights, KV caches, Mamba/GDN intermediate state buffers (`~1.07 GiB`), and CUDA-graph pools, Stock SGLang with `--ple-offload-embedding` peaks at `29,512–29,616 MiB`. A full `BF16` draft `lm_head` and `BF16` draft/target dense projections leave narrow memory margin for multi-tier CUDA graphs (`B in {4, 8}`) or larger verification buffers.
2. **Coupon-Collector MoE Amplification:** Verifying `B = 8` draft tokens in a single target forward pass activates roughly `59` unique experts per MoE layer (`E = 256`, `top_k = 8`). On GDDR7, reading expert weights and dense projections dominates step latency, while rejected draft tokens waste MoE bandwidth whenever acceptance length drops below `~3`.
3. **GDN + PLE Linear-Chain Contract (`topk = 1`):** Unlike pure-Transformer speculative targets, `Qwen4`'s `30` GDN recurrent states and `PLE` N-gram lookups enforce `spec_info.topk == 1` in `SGLang`. Multi-branch tree verification cannot be dropped in without rewriting GDN/PLE state rollback across tree edges and paying a severe Coupon-Collector MoE penalty (`~168` unique experts for `W = 32`).

---

## 2. Benchmark Methodology and the Cloud GPU Clock-Variance Trap

Cloud marketplace RTX 5090 nodes exhibit wide variance in Stock baseline step latency even when GPU model, `575W`–`600W` power limit, and driver family match. Table 1 summarizes observed Stock Arm A baselines (`B = 8`, identical container and benchmark script) across five distinct cloud hosts.

| Host / Profile | Pod ID | CPU / Motherboard / PCIe Link | Driver | Stock Arm A Step (ms/step) | Stock Decode (tok/s) | Stock Target Verify / Sub-Op |
|---|---|---|---|---:|---:|---|
| Ireland (Deterministic `qa-parity`) | `#65224371` | `48` vCPU, PCIe Gen4 (`28.23 GB/s`) | `610.57.04` | `13.3013` | `263.72` | `det=True` (`--enable-deterministic-inference`) |
| Minnesota (`speed-crown` MN) | `#65226531` | `32` vCPU, PCIe Gen5 (`56.26 GB/s`) | `610.57.04` | `10.9673` | `314.21` | `target_verify = 6.990 ms` (Arm B) |
| Texas (`v16.5` Probe) | `#65178431` | `38.4` vCPU, PCIe Gen5 (`49.73 GB/s`) | `615.71.09` | `9.8682` | `347.61` | `target_verify = 6.487 ms` (Arm B) |
| Massachusetts (`v16.6` High-Clock MA) | `#65855015` | `Ryzen 7 9800X3D` (`16` vCPU), Gen5 (`51.47 GB/s`) | `610.57.04` | `9.1798` | `325.71` | `target_verify = 6.257 ms` (Arm B) |
| Finland (`v16.3` Reference FI) | `#65126752` | `Ryzen 7 9800X3D`, Gen5 (`51.06 GB/s`) | `595.99.02` | `9.1732` | `337.23` | `target_verify = 6.208 ms` (Arm B) |

Three methodological controls prevent false conclusions from cross-host clock drift or host CPU throttling:

1. **Same-GPU Paired A/B Protocol:** Stock (`Arm A`) and optimized (`Arm B`) servers run sequentially on the exact same physical GPU (`gpu_uuid` logged per arm), using the same `9` canonical prompts (`3` `general_chat`, `3` `math_reasoning`, `3` `agentic_code`, `512` max tokens) plus the `6`-prompt `mt_neg` suite (`3` `multiturn_code`, `3` `negative_high_entropy`).
2. **Host-Stall Audit (`step_wall - layer_profile`):** Prior runs on a CPU-throttled host (`machine_id = 141927`) revealed `step_wall - median_step_total_ms = +1.458 ms/step` (`9.650 - 8.192 ms`) alongside `2.7×` slower weight loading, masking GPU improvements. On `Pod #65855015`, `step_wall - median_step_total_ms = 6.9847 - 7.035 = -0.050 ms`, confirming zero host CPU stall.
3. **Cryptographic `qa-parity` Linkage:** Every `speed-crown` verdict is fail-closed gated on a valid `PASS_STAGE2A_QA_PARITY` receipt sharing the identical `bundle_tar_sha256` (`257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e`), proving that the exact code bundle passes bit-exact `0.0000%` self-repeat determinism and `TF-PPL <= +0.15%` before non-deterministic speed measurement.

---

## 3. Architecture and the Four Verified Levers (`v16.6` Stack)

### Lever 1: Eliminating Sliding-Window Draft CPU Planning (`676 µs -> 9–15 µs`, `-98.2%`)

In `v16.3` (`Pod #65126752`), CUDA-event layer profiling measured `median_draft_fwd_ms = 1.258 ms` while CUPTI recorded only `0.582 ms` of GPU device execution—a `0.676 ms` (`676 µs`) host-side gap on every step. Tracing `DFlash2DraftModel` initialization on `SGLang 0.5.24.dev1` isolated the root cause: `DFlash2` sets `sliding_window_size = 2047` (`eff_wl = 2047`, `WrapperDispatch.SLIDING_WINDOW`), which fails FlashInfer's `fast_prefill_plan` eligibility check and falls back to `BatchPrefillWithPagedKVCacheWrapper.plan()` on CPU before every draft graph launch.

Attempts to force `MetadataGlueGraph` (`v16.4`–`v16.5`) tripped a fail-closed guard because `SGLang 0.5.24` omits sliding-window static buffers (`sliding_window_static_buffers_missing`). However, passing `--speculative-draft-attention-backend triton` (`--enable-draft-triton-attn`) routes only the `5`-layer drafter to `TritonAttnBackend` (`_fwd_kernel` / `_fwd_kernel_unified`) while leaving the target on `FlashInfer`. This requires no glue graph (`draft_prep = 0.010 ms` on MA), cuts `draft_fwd - draft_subop` from `676 µs` down to `9–15 µs` (`12 µs` on `Pod #65855015`), reduces `post_verify_and_draft` by `-51.6%` (`1.591 -> 0.770 ms`), and removes FlashInfer's draft workspace buffers (`-420 MiB` extra VRAM vs `v16.3`).

### Lever 2: Prompt-Union Dynamic Draft Vocab Shortlist (`248K -> 64K`) + Dual-FP8 Draft/Target

`DFlash2`'s selector reads a `248,320`-entry `lm_head` and executes `flashinfer.top_k(deterministic=True)` (`_radix_topk`) over the entire vocabulary on each step. `v16.6` preserves `target_lm_head` (`248K` `BF16`) untouched (`target_lm_head_mutated = false`) and compresses only the draft `lm_head` into a `136.0 MiB` FP8 buffer (`base_size = 65,536`, `capacity = 69,632`, `active_len = 65,537`), dynamically appending prompt-unique tokens and decode OOV tokens (`20`–`34` appends, `0` dropped, `mean_refresh_us = 104.46 µs` on MA). Combined with `ONLINE-FP8` (`marlin_w8a16`, `gs = 32`) on `122` target projections (`-1,237.5 MiB`) and `16` draft layers (`-206.2 MiB`), plus `DRAFT-QKV-FP8` across all `5` draft layers (`-23.4 MiB`, `fused_kv_preserved = 1`), total peak VRAM drops by `-754.0 MiB` in `speed-crown` (`-926.0 MiB` in `qa-parity`), leaving `1,873.4 MiB` budgeted headroom (`3,373.4 MiB` raw free below `32,141.4 MiB`).

### Lever 3: MoE-Aware `Adaptive-B` (`B in {4, 8}`, `topk = 1`) and Suffix Replay Probe

To reduce Coupon-Collector MoE waste during uncertain generation without violating `Qwen4`'s `topk = 1` contract, a zero-sync EMA hysteresis controller (`shrink_al = 1.95`, `expand_al = 2.25`, `min_dwell_steps = 3`) switches between `B = 4` and `B = 8` CUDA graphs. On `Pod #65855015`, the controller executed `141` steps (`27.5%`) at `B = 4` and `371` steps (`72.5%`) at `B = 8` across `512` profiled steps (`38` switches, `0` overlap fallbacks, `0` telemetry anomalies).

Additionally, the `15`-prompt real-output suffix replay probe (`gamma = 7`, `min_ngram = 8`, `min_skip_len = 6`) ran cleanly on all three `v16.6` pods (`PASS_NEGATIVE_CEILINGS`), achieving `22.13%` hit rate (`AL = 7.259`) on `multiturn_code` on MA (`23.73%`, `AL = 7.679` on MN) while holding `negative_high_entropy` to `0.69%` hit / `0.00%` false hit on MA (`0.00%` / `0.00%` on MN). Crucially, `live_draft_skips` remained `0` in `v16.6` (`suffix_live=0` by default) because SGLang's scheduler overlap-drain hook changed in `0.5.24`, leaving live skip-draft gains unharvested for `v17`.

### Lever 4: Fused `HC4`, `GDN-RMSNorm`, Async Fork-Join, and `< 10s` Rollback

Target verification uses `HC4-MIX` (`mode = b2_tma_2k`, `trigger_layer = 36`, `pdl = 1`), `HC4` combine-norm (`H = 2048`, `BF16`), `GDN-RMSNorm` CUDA kernel (`pdl = 1`), `tiny_gemm_ba` (`in_proj_ba`, `m = 8`), and `ASYNC-DFLASH2` (`trigger_layer = 36`, `join_layer = 39`, reducing `draft_aux_append` to `0.009 ms`). The entire Triton-draft decoupling is controlled by a single `< 10s` reversible environment flag (`SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0`), restoring the `v16.3` FlashInfer draft path with zero weight edits.

---

## 4. Empirical Results and Silicon Reconciliation

### 4.1 Cross-Run RTX 5090 Verification Matrix

| Run / Profile (Host) | Verdict | Step Wall A -> B (ms) | Step Speedup | Decode A -> B (tok/s) | Decode Speedup | Peak VRAM Delta | TF-PPL Delta | Draft Post / CPU Gap |
|---|---|---:|---:|---:|---:|---:|---:|---|
| `v16.3` `qa-parity` (CA `#65124017`) | `PASS_STAGE2A_QA_PARITY` | `13.300 -> 9.158` | `1.4523×` | `263.75 -> 406.45` | `1.5410×` | `-902.0 MiB` | `-0.0518%` (`0.000%` rep) | `1.421 ms` / `418 µs` |
| `v16.3` `speed-crown` (FI `#65126752`) | `PASS_STAGE2A_SPEED_CROWN` | `9.173 -> 7.808` | `1.1748×` | `337.23 -> 466.03` | `1.3819×` | `-334.0 MiB` | `-0.0840%` | `1.591 ms` / `676 µs` |
| `v16.5` Probe (TX `#65178431`) | `FAIL_INCOMPLETE_ARM` | `9.868 -> 7.343` | `1.3439×` | `347.61 -> 493.54` | `1.4198×` | `-754.0 MiB` | `-0.3560%` | `0.795 ms` / `15 µs` |
| `v16.6` `qa-parity` (IE `#65224371`) | `PASS_STAGE2A_QA_PARITY` | `13.301 -> 8.496` | `1.5656×` | `263.72 -> 413.71` | `1.5688×` | `-926.0 MiB` | `-0.0518%` (`0.000%` rep) | `0.902 ms` / `13 µs` |
| `v16.6` `speed-crown` (MN `#65226531`) | `PASS_STAGE2A_SPEED_CROWN` | `10.967 -> 7.952` | `1.3792×` | `314.21 -> 452.72` | `1.4408×` | `-754.0 MiB` | `-0.7015%` | `0.878 ms` / `9 µs` |
| **`v16.6` High-Clock (MA `#65855015`)** | **`PASS_STAGE2A_SPEED_CROWN`** | **`9.180 -> 6.985`** | **`1.3143×`** | **`325.71 -> 463.53`** | **`1.4232×`** | **`-754.0 MiB`** | **`+0.0622%`** | **`0.770 ms` / `12 µs`** |

Note: `v16.5` (`Pod #65178431`) was an unpaired probe that failed fail-closed exclusively on `v160_draft_triton_glue_fallback_detected` before `--enable-draft-triton-attn` was decoupled in `v16.6`. On `Pod #65855015` (compute cost `$0.2756`), canonical category breakdowns reached `639.57 tok/s` (`agentic_code`, `code_01 = 678.62 tok/s`), `633.04 tok/s` (`multiturn_code`, `+17.43%`), `480.87 tok/s` (`math_reasoning`), `340.17 tok/s` (`general_chat`), `439.41 tok/s` E2E (`1.4187×`), and `840.46 tok/s` peak single-prompt decode (`neg_ent_03`; lowest step latency `6.378 ms/step` on `neg_ent_02`).

### 4.2 Hardware Speedup vs. Acceptance-Length Lottery Proof

Under non-deterministic sampling (`T = 1.0`, `top_k = 20`, `top_p = 0.95`), individual prompts can drift in output length and acceptance length (`AL`). Three independent measurements on `Pod #65855015` isolate genuine hardware speedup from stochastic `AL` noise:

1. **100% Per-Prompt Step Wins (`15/15`):** Every prompt across the `9` canonical + `6` `mt_neg` tasks executes faster per verify step (`1.252×` to `1.423×`), with `14/15` decode throughput wins (`math_02` alone dipped `-0.39%` in decode due to `AL 3.631 -> 2.753` while accelerating step latency `9.269 -> 7.054 ms/step`). Across the paired MN + IE runs (`30` prompts) and MA (`15` prompts), step-latency wins stand at `45/45` (`100%`).
2. **Negative-Suite Invariance (`negative_high_entropy`):** On high-entropy prompts designed to resist speculation, `AL` stayed essentially constant on MA (`2.6667 -> 2.6528`), yet decode throughput rose **`+35.51%`** (`291.47 -> 394.96 tok/s`, `9.1312 -> 6.7036 ms/step`; `+32.49%` on MN).
3. **Zero-AL-Drift Single-Prompt Pairs:** Three prompts matched acceptance lengths identically between Arm A and Arm B on `Pod #65855015`: `chat_01` (`AL 2.768 == 2.768`, `299.29 -> 387.24 tok/s`, **`+29.39%`**), `math_03` (`AL 4.785 == 4.785`, `517.47 -> 657.57 tok/s`, **`+27.07%`**), and `neg_ent_02` (`AL 1.835 == 1.835`, `201.80 -> 287.18 tok/s`, **`+42.31%`**, `9.076 -> 6.378 ms/step`).

### 4.3 CUPTI Sub-Op Dissection (`Pod #65855015`)

CUPTI CUDA-activity profiling over `3` warmup replay steps (`block_size = 8`) captured `8.017 ms/step` total concurrent device kernel time (`6.257 ms/step` wall `target_verify`) and `0.649 ms/step` for `draft_fwd`.

| Verify Bucket (`8.017 ms/step` Device Sum) | Device ms/step | Share | Calls/step | Dominant Kernels & Roofline Bottleneck |
|---|---:|---:|---:|---|
| `dense_proj_gemm` | `2.6663` | `33.26%` | `255.0` | Marlin W8A16 (`1.3611 ms`, `123` calls) + single `cutlass_80 BF16 lm_head` (`0.6187 ms`, `7.72%`, `1` call) + `cutlass_80` BF16 GEMMs (`0.3210 ms`, `51` calls) + `tiny_simt` (`0.2463 ms`, `30` calls) + `splitKreduce` (`0.1192 ms`, `50` calls) |
| `moe_nvfp4` | `1.9399` | `24.20%` | `200.0` | Marlin MoE GEMM1 (`1.0628 ms`, `40` calls) + Marlin MoE GEMM2 (`0.6219 ms`, `40` calls) + `_moe_align_small_numel` (`0.1463 ms`, `40` calls) |
| `hc4_norm_residual` | `1.7612` | `21.97%` | `288.0` | `hc4_mix_b2_up_tma` (`0.4981 ms`, `81` calls) + `hc4_mix_b2_down_tma` (`0.4408 ms`, `81` calls) + `gdn_rmsnorm_gated` (`0.5066 ms`, `30` calls) + `hc4_combine_norm_2048` (`0.2687 ms`, `79` calls) |
| `other_cuda` | `0.8238` | `10.28%` | `329.0` | Elementwise activations (`act_and_mul`), `_gemv_kernel` (`0.1166 ms`, `40` calls), `_compact_kv` (`0.1089 ms`, `10` calls) |
| `linear_attn_gdn` | `0.6244` | `7.79%` | `60.0` | `fused_sigmoid_gating_delta_rule_update_kernel` (`0.5398 ms`, `30` calls) + `conv1d` updates |
| `full_attn_qsa` | `0.1014` | `1.26%` | `51.0` | `10` sparse full-attention layers (`FlashInfer`) |
| `copy_and_memset` + `lm_head_and_sampling` + `ple_embed` | `0.0999` | `1.25%` | `86.0` | Copies (`0.0759 ms`), sampling (`0.0157 ms`), `ple_embed` (`0.0083 ms`, `2` calls) |

In `draft_subop_profile` (`0.649 ms/step` device across `44` unique kernels), `draft_mlp_or_fc` accounts for `0.3832 ms` (`59.08%`, `Marlin` `0.2404 ms` + `nvjet_sm120` `0.0922 ms` shortlist GEMM), `other_draft` `0.1421 ms` (`21.91%`, including Triton `_fwd_kernel` at `0.1079 ms`), `copy_and_memset` `0.0462 ms` (`7.12%`), `draft_attn_qkv_o` `0.0312 ms` (`4.81%`), `draft_grouped_conv` `0.0240 ms` (`3.71%`), `radix_topk` `0.0182 ms` (`2.80%`), and `selector_lattice_walk` `0.0037 ms` (`0.57%`).

### 4.4 Zero-Extrapolation Honesty Note

> Rather than normalizing or extrapolating `463.53 × (3.647 / 3.245)` to claim `~521 tok/s`, we report `463.53 tok/s` as observed and evaluate architectural gains via hardware-invariant `ms/step` (`6.9847 ms`), deterministic `qa-parity` throughput (`413.71` vs `406.45 tok/s`), and fixed-`AL` / negative-suite wins.

On `Pod #65855015`, canonical `decode_only_tps` is `463.53 tok/s` (`AL = 3.2445`), sitting `-2.50 tok/s` below `v16.3`'s `466.03 tok/s` (`Pod #65126752`, `AL = 3.6470`) despite `v16.6` cutting step wall latency by `-0.8235 ms/step` (`6.9847` vs `7.8082 ms`, `-10.55%`). Because decode throughput equals `AL / (ms_per_step / 1000)`, a `-11.0%` lower stochastic `AL` sample in a 9-prompt non-deterministic run offsets the `-10.55%` step-time reduction in the pooled headline number.

---

## 5. Negative Results, `H200` Cross-Architecture Lessons & Open Upstream PRs

Engineering discipline requires sealing negative outcomes with the same precision as wins:

1. **H200 SXM (`SM90a`) Bit-Exact Determinism vs. Latency Roofline (`Pod #64452816` & `Pod #64608277`):** Fixing workspace dtype guards and `HC4` combine-norm kernels achieved `9/9` bit-exact parity (`4,304 / 4,304` tokens, `21,520 / 21,520` top-5 FP64 logprobs at `TVD = 0.0`, `TF-PPL 7.617049 == 7.617049`). Under pure-speed `B = 8` (`return_logprob = False`, `Pod #64608277`), `H200` reached `6.8693 ms/step` (`1.0349×` vs Stock `7.1090 ms`, `443.36 tok/s` E2E, `463.82 tok/s` decode, `9/9` step wins). Yet CUPTI revealed that on H200 `SM90a`, Stock `HC4` Triton `_hc_mix_persistent_kernel` (`0.9045 ms`, `14.26%`) used `132` CTAs spin-waiting on GPU-scope `acq_rel` grid barriers `81` times per step.
2. **Custom `v4g_e256` NVFP4 MoE Kernel `NO_GO` (`Pod #64710776` & `Pod #64733295`):** On H200 `SM90a`, a custom single-launch fused decode NVFP4 MoE kernel (`E = 256`, `H = 2048`, `I = 512`, `top_k = 8`) was hardened after Run 1 (`16 B` register spill) to **`0 B` stack / `0 B` spill** across all `4` kernels (`4` CTAs/SM, `10/10` correctness suites passing, `cos >= 0.99999571`). Under `2`-bank L2-cold timing (`864 MiB >> 60 MiB` L2), the best variant (`v4g_s3_resv0_pdl0`, `actE = 38`) measured `50.676 µs` dual-stream (`47.920 µs` isolated, `1.327 TB/s`) vs `sm90_grouped_v144` at `53.844 µs` (`1.062×`) and Stock Marlin MoE's `~43.7 µs/layer` CUPTI total bucket (`1.7478 ms / 40` layers in `Pod #64608277`, comprising `1.4174 ms / 40 = 35.4 µs/layer` for Marlin GEMM1+GEMM2 alone plus `0.1931 ms` `_moe_align` and `0.0821 ms` `route_warp`). The smaller `Qwen4` per-expert tile (`H = 2048`, `I = 512`, `4×` smaller work per CTA than `H = 4096`, `I = 1024`) exposed a `~33 µs` fixed split-K `__threadfence()` and global ticket spin-wait floor, while Hopper `PDL` added `+2.84 µs` sync tax. Similarly, `cuda_align64` beat Triton `_moe_align` (`2.030` vs `3.439 µs`, `1.69×`) but saved only `0.056 ms/step` (`< 1%`). Both were closed `NO_GO`, avoiding `~$0.91` in redundant full-server A/B runs.
3. **`v15.0` SM120 Screening (`Pod #64993499`):** Three candidate RTX 5090 changes failed Stage-1 silicon gates and were excluded: FP8 quantization of `shared_down_proj` regressed `0.386×` (`15.637` vs `6.033 µs` BF16), `hc4_mix b3_pers_1k` lost `+0.3137 ms/step` to `b2_tma_2k`, and `flashinfer_cutlass` NVFP4 MoE (`M = 8`, `E = 256`) ran `1.89×` slower than Marlin (`93.864` vs `49.705 µs/layer`).
4. **Upstream SGLang PRs (`sgl-project/sglang`, Verified Open as of 2026-12-14):** Four standalone kernel and speculative PRs extracted from this work are open upstream:
   - **[#55476](https://github.com/sgl-project/sglang/pull/55476):** DFlash2 CUDA `selector`/`walk` and fused unpacked TP merge kernels (`SM80`/`SM89`/`SM90` + `SM100` fallback).
   - **[#55424](https://github.com/sgl-project/sglang/pull/55424):** Warp-aggregated `moe_align` (`__ballot_sync`/`__match_any_sync`) and filtered persistent `silu_and_mul` (`1.87×–1.91×` composite on `H200`, `47` test cases).
   - **[#55579](https://github.com/sgl-project/sglang/pull/55579):** Marlin scratch-cache optimization (`perf/marlin-scratch-cache`).
   - **[#55576](https://github.com/sgl-project/sglang/pull/55576):** `SM90` direct BF16 and FP32 CuTeDSL paths in `muse_spark_router_gemv` (`1.17×–4.56×` on `1× H200` `E = 256`, `K = 8192`).

---

## 6. Threats to Validity, Limitations & the `v17–v19` Two-Tier Roofline Roadmap

### 6.1 Threats to Validity and Scope Limits

- **Composite Stack Evaluation:** `v16.6` was evaluated as a paired A/B stack against Stock SGLang; a single-host `4`-factor leave-one-out ablation matrix isolating `DRAFT-TRITON-ATTN`, `SHORTLIST`, `DRAFT-QKV-FP8`, and `Adaptive-B` on identical clock hardware has not yet been executed.
- **Suite Size and Concurrency:** All benchmarks evaluate `15` prompts (`9` canonical + `6` `mt_neg`, `512` max tokens) at batch concurrency `cc = 1` on a single model family (`Qwen4-35B-A3B`). Multi-user scaling (`cc >= 2`) and long-context regimes (`> 8K` tokens) remain empirically unverified in this campaign.
- **Non-Deterministic `AL` Coupling:** While step-latency and `qa-parity` metrics are consistent across hosts, pooled non-deterministic decode `tok/s` retains run-to-run `AL` variance (`3.245` on MA vs `3.608` on MN).

### 6.2 Why Draft Micro-Tuning Is Finished — and Where Physics Points Next (`v17`–`v19`)

With `post_verify_and_draft` compressed to `0.770 ms` (`10.9%` of `7.035 ms` profiled step time) and the draft CPU planning gap at `12 µs`, further draft kernel tuning hits a hard Amdahl ceiling (`<= 0.15 ms` remaining). By contrast, `target_verify` consumes `6.257 ms` (`88.9%`), exposing three unexploited Tier-1 levers (`v17`) and three Tier-2 paradigm breaks (`v18–v19`):

1. **Target `lm_head` FP8 / NVFP4 Quantization (`0.6187 ms -> ~0.28 ms` est.):** CUPTI shows `cutlass_80_wmma_tensorop_bf16` running a single `BF16` GEMM over `[248320, 2048]` (`970 MiB`) consumes `0.6187 ms/step` (`7.72%` of device time, `92%` GDDR7 bandwidth peak). Quantizing `target_lm_head` under a strict `TF-PPL <= +0.15%` QA gate saves an estimated `~0.34 ms/step` and frees `~485–500 MiB` additional VRAM.
2. **Live Suffix Skip-Draft + `Adaptive-B {4, 8, 16}` (`live_draft_skips: 0 -> active`):** Repairing SGLang `0.5.24` scheduler overlap-drain detection turns the verified `mt_code` suffix replay (`22.13%`–`23.73%` hit rate, `AL = 7.259`–`7.679`) into live skip-draft steps (`-0.770 ms` per hit), while unlocking `B = 16` verification graphs within the `1,873.4 MiB` budgeted headroom (`3,373.4 MiB` raw free, plus `~500 MiB` if `lm_head` is quantized).
3. **`HC4 + GDN` Kernel-Launch Fusion (`348` calls across `2.386 ms`; `301` core launches = `2.254 ms`):** Combining `hc4_norm_residual` (`1.7612 ms`, `288` calls/step; specifically `81` up + `81` down + `79` combine-norm + `30` `gdn_rmsnorm`) and `linear_attn_gdn` (`0.6244 ms`, `60` calls/step, including `30` GDN updates) accounts for `2.386 ms` of device time (`348` bucket calls total, of which those five core kernels account for `301` launches and `2.254 ms`). Fusing adjacent residual-norm boundaries reduces memory round-trips and launch gaps.
4. **Projected `v17` Envelope (Model Projection, Unmeasured):** Combining these three Tier-1 levers targets `~5.7–6.0 ms/step` (`~550–620 tok/s` pooled decode, `~850–1,000+ tok/s` on `multiturn_code` / `agentic_code`).
5. **Tier-2 Paradigm Horizon (`v18`–`v19`):** Narrow GDN + PLE Tree Speculation (`W = 8..12`) to lift `general_chat` (`AL 2.32`) while bounding Coupon-Collector MoE fan-out on `E = 256`; On-Policy Draft Distillation / EAGLE-3 Draft Brain (`AL ~3.2 -> 5.0+` where suffix matching is `<= 1.4%`); and Multi-User `cc >= 2..16` `Riding Verify` overlap to amortize dense projections (`33.26%`) and shared MoE weights (`24.20%`) across concurrent requests.

---

## 7. Reproducibility and Cryptographic Provenance Appendix

- **Software Stack:** `SGLang 0.5.24.dev1+gcd1dc28`, `PyTorch 2.14.1+cu130`, `CUDA 13.0`, NVIDIA drivers `610.57.04` (`v16.6` IE/MN/MA), `615.71.09` (`v16.3` CA, `v16.5` TX), `595.99.02` (`v16.3` FI).
- **Instant `< 10s` Rollback Flag:** `SGLANG_HYPERION_V160_DRAFT_TRITON_ATTN=0` (disables Triton draft attention and restores the `v16.3` FlashInfer path without modifying base weights).

| Artifact | SHA-256 Digest | Notes |
|---|---|---|
| Deterministic `v16.6` Deployment Payload Bundle (`.tar.gz`) | `257442cf91b763ca4abe29af5ff2af26c91230facf5a34423e4c2087f545de3e` | Identical across IE `qa-parity`, MN `speed-crown`, MA High-Clock `speed-crown` |
| `v16.6` `qa-parity` Report (`Pod #65224371`, IE) | `43e41343a95a52f366d793c37ff635329b06be39670e0e4d132ce803396407f2` | `PASS_STAGE2A_QA_PARITY`, `TF-PPL -0.051831%`, `0.000%` self-repeat |
| `v16.6` `qa-parity` Ledger (`Pod #65224371`, IE) | `7dda7a28f3e535acd5406c0d22982b2d8c8e5489ba05022e3440cae22c1a3466` | `7/7` manifest verified |
| `v16.6` `speed-crown` Report (`Pod #65226531`, MN) | `27c762a750484ad5c85698fe697205d4b318cd559d59e5a64f13bbe5b7f3628d` | `PASS_STAGE2A_SPEED_CROWN`, `1.4408×` decode, `1.3792×` step |
| `v16.6` `speed-crown` Ledger (`Pod #65226531`, MN) | `809c2ba6ff04c2ff20f746188a2c43b2a567b054f2171a3473db714430fe35f2` | `8/8` manifest verified |
| `v16.6` High-Clock Report (`Pod #65855015`, MA) | `d9be06342653549fe95f95b37ae75f053c4bdffbb5a724662299f98e697aaeef` | `PASS_STAGE2A_SPEED_CROWN`, `6.9847 ms/step`, `15/15` step wins |
| `v16.6` High-Clock Ledger (`Pod #65855015`, MA) | `c2cd60baf111f5fde95476f9262300294ae38fa6c022ad69f2e140c0038895af` | `8/8` manifest verified |
| `v16.3` `qa-parity` Bundle / Report (`Pod #65124017`, CA) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `c700ec109888d52eda99a0e77fcc2e6b6d90305dc74b70e7ab598e9be561a3cc` | Reference `v16.3` `qa-parity` baseline |
| `v16.3` `speed-crown` Bundle / Report (`Pod #65126752`, FI) | `cb1ed29fb980aec49f8e1febedf248874839d2b417570fdd00cf7fba04177486` / `6675eac2d5b0b5e0fb903c66b5c0c019a9f78f25b9b2acded3bf046d762b5977` | Reference `v16.3` `466.03 tok/s`, `7.8082 ms/step` |
| `v16.5` Triton Probe Bundle / Report (`Pod #65178431`, TX) | `e3c0afc778c936baf7b2abc370e0afc72db877aeb1acec8f078eb3bbcf5a0369` / `d371ca374eaccb2dd42f2bac634d0eaa77cdf344325accb4a76814ce0a7502d6` | Unpaired probe (`493.54 tok/s`, `7.3432 ms/step`) |

---

*Built at **NoHuman Lab** — Independent Systems, GPU Kernel & Formal Verification Research. Read [Dossier #03 (7-Stage Pure-Rust Lean 4 `--trust=0` Verifier)](https://nohumanlab.com/posts/2026-12-03-lean4-trust-zero-7-stage-verifier/), [Dossier #02 (1.01 PF/s Hopper SM90 NVFP4 MoE)](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/), [Dossier #01 ($0.14 H100 → H200 Trap)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/), or browse [All Research Dossiers](https://nohumanlab.com/posts/). We do not predict the future. We author it.*

## How to Cite (NHL-TR-2026-04)

```bibtex
@techreport{nohumanlab2026rtx5090_sub7ms_qwen4,
  author      = {{NoHuman Lab}},
  title       = {{Sub-7ms Speculative Decoding for Qwen4-35B-A3B on a Single RTX 5090: Silicon Dissection \& v17--v19 Roadmap}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-04},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-14-rtx5090-sm120-sub7ms-qwen4-35b/}
}
```

<!-- Canonical: https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/ | Language: en | Updated: 2026-12-06 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/ (th) · https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-zh/ (zh-Hans)
- **Published:** 2026-12-03
- **Updated:** 2026-12-06

# Breaking `1.01 PF/s` on Hopper SM90 NVFP4 MoE — and Why Per-Token `W4A8` Crushes Massive-Activation Sinks

**By NoHuman Lab** · December 3, 2026 · [nohumanlab.com](https://nohumanlab.com) · [hopper-nvfp4-moe-bench (GitHub)](https://github.com/nohumanlab/hopper-nvfp4-moe-bench) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs-th/) · [All Research Dossiers](https://nohumanlab.com/posts/)

*Deployed NVIDIA Hopper (`H100` / `H200`) clusters power the majority of global frontier inference yet lack native FP4 Tensor Cores, stranding stock `NVFP4` Mixture-of-Experts serving on Marlin `W4A16` at `255.8 TFLOP/s`. Here is how our bounded evolution architecture broke `1,009.9 TFLOP/s` (`1.01 PF/s`, surpassing H200's `989.4 TF` dense BF16 peak) with `0/45` register spills—why our real-weight accuracy gate still flagged its `+1.481%` perplexity drift—and how bounded sub-row blockwise scaling resolves the E4M3FN subnormal crushing trap.*

---

## 1. The Hopper NVFP4 Capital Efficiency Gap: Unlocking `3×–4×` Latent Silicon Peak

NVIDIA ModelOpt `NVFP4` Mixture-of-Experts checkpoints—such as `nvidia/Qwen3-30B-A3B-NVFP4` (`48` MoE layers × `128` experts = `6,144` FP4 experts) and `DeepSeek` / `Mixtral`-class sparse models—pack weights down to 4-bit micro-scaled `E2M1` blocks (`16` elements per `E4M3FN` scale factor plus a per-tensor FP32 `s2` scale).

On Blackwell (`SM100`, `B200`), native `tcgen05` FP4 Tensor Cores execute those weights directly. Across the global installed base of **Hopper (`SM90a`, `H100` / `H200`)** datacenter GPUs, however, native FP4 Tensor Cores do not exist. Stock serving stacks fall back to **Marlin `W4A16`**, dequantizing weights into `BF16` and running against Hopper's `989.4 TFLOP/s` BF16 ceiling:

- **Marlin `W4A16` on `1× NVIDIA H200 SXM` (`EP=1 Dense M=8192`, `H=4096`, `I=4096`, `top_k=8`, `E_local=32`):** `25,785 µs` → **`255.8 TFLOP/s`**.
- **Hopper `H200 SXM` FP8 Tensor Core peak:** **`1,978.8 TFLOP/s`** (`2×` BF16 dense peak across `132` SMs and `4.8 TB/s` HBM3e).

Between Marlin's `255.8 TF` and Hopper's `1,978.8 TF` FP8 peak sits a direct **infrastructure capital-efficiency gap**. Enterprises have billions of dollars deployed in `H100` and `H200` fleets; unlocking `3×–4×` latent grouped-MoE throughput on existing Hopper silicon extends cluster economic lifespan and slashes inference cost per token without waiting on full-fleet Blackwell CapEx replacement.

Bridging that gap safely requires solving two tightly coupled engineering constraints:

1. **Silicon Efficiency:** Can a warp-specialized `SM90a` `TMA` + `WGMMA` Grouped MoE engine dequantize `NVFP4` weights directly into `FP8 E4M3FN` tensor operands (`W4A8`) with **zero register spills (`0/45`)** across every compiled template?
2. **Numerical Physics:** When activations are quantized dynamically to `FP8 E4M3FN`, what happens when a real LLM emits **massive-activation outlier spikes** (`x[:, 0] ≈ 8,192.0`) alongside normal channels (`std ≈ 0.05`)?

Our bounded evolution loop (`Gen 2 → Gen 3 → Gen 4`) answered both on bare `NVIDIA H200 SXM` silicon—and proved why celebrating peak TFLOP/s without a real-weight accuracy gate ships silent model degradation.

---

## 2. The Verified `1× NVIDIA H200 SXM` 4-Point Pareto Frontier

All measurements below were captured on a single `NVIDIA H200 SXM` (`132` SMs, `141 GB` HBM3e, `4.8 TB/s`) inside CUDA Graphs (`5` warmup runs, `15` replay iterations, `5` median repetitions; `5` replay iterations at dense `EP=1 M=8192`). Kernel geometry is `H = 4096`, `I = 4096`, `top_k = 8`, `E_local = 32` (`EP=8` global `E = 256`; `EP=1` dense `E = 32`, `65,536` routed token-expert pairs, `6.597 TFLOP` exact GEMM1+GEMM2 work). End-to-end serving accuracy and throughput were measured on real `nvidia/Qwen3-30B-A3B-NVFP4` weights (`6,144` NVFP4 experts, `4,224` scored perplexity tokens, `4,232`-token batched prefill).

| Mode | PTXAS Spills / Warn | `EP=8 M=512` | `EP=8 M=2048` | `EP=8 M=4096` | `EP=8 M=8192` | `EP=1 M=8192` | `8192×` Sink `rel_l2` | `Qwen3` PPL Δ | `Qwen3` Prefill | `Qwen3` GSM8K |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **Marlin `W4A16`** | — | `499.7 µs` | `1,175.2 µs` | `1,849.9 µs` | `3,421.7 µs` | `25,785 µs` (`255.8 TF`) | `0.0000` | `+0.000%` (`19.2634`) | `27,827 tok/s` (`1.00×`) | `8/8` (`7.68s`) |
| **Gen 2 `SM90 W4A16`** | `0/45` · `0` | `503.0 µs` | `807.7 µs` | `1,032.7 µs` | `1,522.0 µs` | `10,440 µs` (`631.9 TF`) | `0.0000` | **`+0.030%`** (`19.3239`) | `33,095 tok/s` (`1.18×`) | `8/8` (`1.99s`) |
| **Fine-Grained Blockwise Ref.** | `0/45` · `0` | `650.2 µs` | `771.4 µs` | `1,113.1 µs` | `1,763.5 µs` | `11,394 µs` (`579.0 TF`) | **`0.0768`** | **`+0.108%`** (`19.3131`) | `31,324 tok/s` (`1.12×`) | `8/8` (`2.22s`) |
| **Gen 4 Sub-Row `W4A8` (Default)** | **`0/45` · `0`** | **`473.5 µs`** | **`729.6 µs`** | **`981.5 µs`** | `1,646.0 µs` | **`10,931 µs` (`603.5 TF`)** | **`0.0925`** | **`+0.774%`** (`19.4126`) | **`32,315 tok/s` (`1.16×`)** | **`8/8` (`1.95s`)** |
| **Gen 3 Per-Token `W4A8`** | **`0/45` · `0`** | **`470.7 µs`** | **`587.5 µs`** | **`715.5 µs`** | **`1,067.5 µs` (`774.0 TF`)** | **`6,532.6 µs` (`1,009.9 TF`)** | `0.2958` | `+1.481%` (`19.5488`) | **`34,286 tok/s` (`1.23×`)** | **`8/8` (`1.73s`)** |

Three headline numbers jump out immediately:

1. **Gen 3 Per-Token `W4A8` reached `1,009.9 TFLOP/s` (`1.01 PF/s`, `3.95×` Marlin)** on a single H200 SXM, crossing H200's theoretical dense BF16 peak (`989.4 TF`) on real grouped-MoE execution (`EP=1 M=8192`) and reaching `774.0 TF` (`3.21×` Marlin) under sparse `EP=8 M=8192`.
2. **Our Split-Trust Real-Weight Gate Flagged Gen 3 Immediately:** Despite passing `8/8` GSM8K in `1.73s` (`4.44×` faster than Marlin's `7.68s`), Gen 3 Per-Token drifted **`+1.481%` perplexity** on `Qwen3-30B-A3B-NVFP4`—exceeding our calibrated **`<= 1.25%` cross-corpus production accuracy ceiling** (`[-5.0%, +1.25%]`).
3. **Every Single Compiled Template Passed `0 / 45` PTXAS Register Spills:** Cold JIT compilation completed in **`35.11s`** with **`0` compiler warnings** and **`0` spill stores / `0` spill loads** across all `45` emitted `sm_90a` entry points.

---

## 3. First-Principles Physics: Why Per-Token `W4A8` Crushes Massive-Activation Sinks

Why did a kernel running bitwise-clean `W4A8` matrix math suddenly lose `+1.481%` perplexity on real `Qwen3-30B-A3B-NVFP4` weights when synthetic unit tests with Gaussian inputs `N(0, 1)` looked almost lossless?

Because modern LLMs do not have Gaussian activations. Attention-sink tokens routinely carry **massive-activation outlier spikes** in a handful of channels (`x[:, 0] ≈ 8,192.0`) whose weight columns lie near the null space (`W[:, 0] ≈ 0`), while the remaining `4,095` signal-bearing channels live at `std ≈ 0.05`.

Now compute what happens under **symmetric per-token `FP8 E4M3FN` quantization** (`bias = 7`, no `Inf`, `0x7F = NaN`, max finite magnitude `E4M3FN_MAX = 448.0`, smallest positive subnormal `2^-9 = 1/512`):

> Per-token scale: `scale = amax / 448.0 = 8192.0 / 448.0 = 18.285714`. Minimum non-zero E4M3FN subnormal step: `2^-9 × scale = 18.285714 / 512 = 0.035714` — `71%` of an entire standard deviation (`0.05`) of the real signal channels!

Every normal activation value below `0.01786` is **crushed to exact zero**, and every surviving channel is quantized onto a handful of coarse subnormal rungs. Even worse, inside Hopper's FP8 `wgmma.mma_async` tensor instruction, internal K-dimension accumulation uses a **14-bit mantissa (`FP22`)** before promoting to FP32 registers—compounding quantization error across a `4096`-wide hidden reduction.

You can reproduce the exact E4M3FN subnormal crushing math in `< 2 seconds` on any CPU with pure Python:

```python
E4M3FN_MAX = 448.0
sink_val, std = 8192.0, 0.05
pertok_scale = sink_val / E4M3FN_MAX        # 18.285714
min_subnormal_step = pertok_scale * (2**-9) # 0.035714 (~0.71 * std!)
```

Running our deterministic 1D E4M3FN codebook simulation (`H = 4096`, `x[:, 0] = 8192.0`, `x[:, 1:] ~ N(0, 0.05^2)`) exposes the exact scaling physics before touching a GPU:

| Quantization Granularity | Isolated 1D `cos` | Isolated 1D `rel_l2` | Error Reduction (1D) | Live H200 Full Kernel `cos` | Live H200 Full Kernel `rel_l2` | Live Error Reduction |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **Per-Token (`1×4096`)** | `0.979439` | `0.20603` | `1.00×` | `0.958126` | `0.29577` | `1.00×` |
| **Gen 4 Sub-Row Blockwise** | **`0.998365`** | **`0.05722`** | **`3.60×` lower** | **`0.995714`** | **`0.09252`** | **`3.20×` lower** |
| **Fine-Grained Reference** | **`0.999022`** | **`0.04424`** | **`4.66×` lower** | — | **`0.07680`** | **`3.85×` lower** |

By confining the `8,192.0` outlier spike inside a localized sub-row scaling domain instead of stretching a single scale across the full hidden row, the vast majority of signal-bearing channels retain tight local E4M3FN dynamic range—cutting live H200 full-kernel `rel_l2` error by **`3.20×–3.85×`** with zero subnormal collapse.

---

## 4. Bounded Hardware Evolution: Zero-Spill Execution Without Compromising Accuracy

Knowing that sub-row `FP8` rescues accuracy is only half the problem. Naive blockwise scaling forces frequent FP32 scale promotions along the inner reduction dimension—stalling Hopper's `WGMMA` Tensor Core pipeline and pushing register pressure past Hopper's `255`-register-per-thread hardware cliff into catastrophic local-memory spills.

Our Bounded RSI hardware loop (`Gen 2 → Gen 4`) resolved both bottlenecks simultaneously behind deterministic silicon verification:

1. **Hardware-Grounded Warp-Specialized Architecture:** Separating asynchronous memory-movement warps from tensor-math warps and co-scheduling sub-row FP32 scale promotions behind active tensor issue eliminates pipeline stalls while staying strictly beneath Hopper's SM register ceiling *(specific warp-group register partitioning, tile granularity, and pipeline scheduling parameters are retained as proprietary NoHuman Lab IP)*.
2. **Fail-Closed PTXAS Audit Gate (`0 / 45` Spills):** Every candidate build automatically audits `nvcc -Xptxas -v` telemetry across all `45` compiled `sm_90a` entry points and fails closed if **any** kernel reports `spill stores > 0`, `spill loads > 0`, or compiler warnings `> 0`.
3. **Production-Serving Dominance on Real `EP=8` Regimes:** Because Gen 4 Sub-Row `W4A8` hides scaling overhead behind Tensor Core execution rather than stalling like the fine-grained reference arm, it **outperforms `Gen 2 SM90 W4A16` across the entire real-world `EP=8 M=512..4096` serving curve**:
   - `EP=8 M=512`: **`473.5 µs`** vs `503.0 µs` (`SM90 W4A16`) and `650.2 µs` (Fine-Grained Ref.)
   - `EP=8 M=2048`: **`729.6 µs`** vs `807.7 µs` (`SM90 W4A16`) and `771.4 µs` (Fine-Grained Ref.)
   - `EP=8 M=4096`: **`981.5 µs`** vs `1,032.7 µs` (`SM90 W4A16`) and `1,113.1 µs` (Fine-Grained Ref.)

---

## 5. End-to-End `Qwen3-30B-A3B-NVFP4` Proof (`6,144` Real Experts)

Microbenchmarks can hide framework overhead, routing jitter, or weight-scale mismatches. We verified all five arms end-to-end inside a production serving engine on real `nvidia/Qwen3-30B-A3B-NVFP4` weights (`48` MoE layers, `6,144` NVFP4 experts, `4096`-token context, single H200 SXM):

- **Identical Memory Footprint (`17.05 GB` vs `17.06 GB` Marlin):** Zero extra weight VRAM overhead across all `6,144` NVFP4 experts.
- **Gen 2 `SM90 W4A16`:** `33,095 tok/s` prefill (**`1.18×`** Marlin), **`+0.030%` PPL Δ** (`19.3239` vs `19.2634`), **`8/8` GSM8K in `1.99s`** (`3.86×` faster than Marlin's `7.68s`).
- **Gen 4 Sub-Row `W4A8` (Default):** `32,315 tok/s` prefill (**`1.16×`** Marlin), **`+0.774%` PPL Δ** (`19.4126`, passing our calibrated `<= 1.25%` cross-corpus real-weight gate cleanly on the 4-domain reference suite), **`8/8` GSM8K in `1.95s`** (**`3.94×`** faster than Marlin).
- **Gen 3 Per-Token `W4A8`:** `34,286 tok/s` prefill (**`1.23×`** Marlin), **`8/8` GSM8K in `1.73s`** (`4.44×` faster), but **`+1.481%` PPL Δ** (`19.5488`), intentionally held behind explicit opt-in gating rather than forced as default.

Notice a crucial serving lesson in those numbers: **all four `SM90` arms cut GSM8K wall-clock latency by `3.46×–4.44×`** (`7.68s → 1.73s–2.22s`) because our fused `SM90` MoE path eliminates the severe Marlin decode and CUDA-Graph launch overhead across all `48` layers.

---

## 6. Radical Honesty: Production Operating Profiles & Hardware Scope

No single kernel mode wins every workload. Rather than hiding accuracy trade-offs behind a cherry-picked peak bar chart, our serving architecture exposes three clean operating profiles along the verified Pareto frontier:

1. **High-Fidelity Profile (`Gen 2 SM90 W4A16`)** when your priority is **near-exact BF16 activation fidelity (`+0.030%` PPL Δ)** on sensitive reasoning, financial, or code workloads—delivering **`2.47×` kernel throughput** (`631.9 TF`), **`1.18×` Qwen3 prefill**, and **`3.86×` faster GSM8K** at `1.000×` VRAM.
2. **Balanced Production Profile (`Gen 4 Sub-Row W4A8`, Default)** for **production `EP=8` serving**: passes the calibrated `<= 1.25%` cross-corpus real-weight PPL gate (`+0.774%` on the 4-domain reference suite, separating cleanly from Gen 3's `+1.481%`), cuts `8192×` sink error **`3.20×`** vs per-token, beats `W4A16` across `EP=8 M=512..4096`, and delivers **`3.94×` GSM8K speedup**.
3. **Throughput-First Profile (`Gen 3 Per-Token W4A8`)** strictly for **maximum-throughput batch prefill or synthetic pipelines** (`1,009.9 TFLOP/s` / `1.01 PF/s`, `3.95×` Marlin, `1.23×` E2E prefill) where `+1.48%` perplexity drift is explicitly budgeted and validated on your downstream evaluation suite.
4. **Explicit Hardware Scope (`SM90` Only):** This engine is engineered specifically to unlock FP8 Tensor Core throughput on **NVIDIA Hopper `SM90` (`H100` / `H200`)** fleets where native FP4 Tensor Cores do not exist. On **Blackwell (`SM100`, `B200`)**, workloads should dispatch directly to native `tcgen05` FP4 hardware instructions.

---

## 7. Independent Offline Verification & Ed25519 Silicon Witness Receipts

Every figure, FLOPs formula, E4M3FN codebook simulation, `ptxas` zero-spill parser, and offline receipt verifier in this monograph is published under Apache-2.0 in **[github.com/nohumanlab/hopper-nvfp4-moe-bench](https://github.com/nohumanlab/hopper-nvfp4-moe-bench)** (`< 3 seconds`, `$0` GPU cost, sealed by `MANIFEST.sha256`):

- **Zero-Dependency RFC 8032 Ed25519 Verifier (`verify_silicon_receipt.py`):** Verifies signed live Tier-2 `1× H200 SXM` witness receipts (`SILICON_RECEIPT.json`), challenge-nonce binding, `0/45` PTXAS zero-spill parity, calibrated `[-5.0%, +1.25%]` cross-corpus PPL gate parity, and 21-digest trade-secret redaction using Python 3 stdlib only.
- **Example Rehearsal Witness Receipt (`R5`, `2026-12-04`):** Our live `1× NVIDIA H200 SXM` rehearsal (`nonce=nhl-rehearsal-r5-20261204`, `SILICON_RECEIPT.json` SHA-256 `eb9f1fd8...`) measured **`1,050.7 TFLOP/s`** (`1.05 PF/s`) Gen 3 peak, **`0 / 45` PTXAS spills (`0` warnings)**, and **`+0.4071%`** paired `Qwen3-30B-A3B-NVFP4` Gen 4 PPL Δ—signed by an **ephemeral per-session rehearsal Ed25519 public key (`3b1f2bf9...`, non-root)** and independently verified by `verify_silicon_receipt.py`. Dedicated partner evaluations under NDA (`hello@nohumanlab.com`) bind live silicon runs to partner-chosen challenge nonces and fresh per-session signing keys.

---

*Built at **NoHuman Lab** — Independent Systems, GPU Kernel & Formal Verification Research. Audit the Tier-1 suite at [github.com/nohumanlab/hopper-nvfp4-moe-bench](https://github.com/nohumanlab/hopper-nvfp4-moe-bench), read [Dossier #01 ($0.14 H100 → H200 Trap)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/), or browse [All Research Dossiers](https://nohumanlab.com/posts/). We do not predict the future. We author it.*

## How to Cite (NHL-TR-2026-02)

```bibtex
@techreport{nohumanlab2026hopper_nvfp4_moe,
  author      = {{NoHuman Lab}},
  title       = {{Breaking 1.01 PF/s on Hopper SM90 NVFP4 MoE --- and Fixing E4M3FN Massive-Activation Crushing}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-02},
  year        = {2026},
  month       = dec,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-12-03-hopper-sm90-nvfp4-moe-1pfs/}
}
```

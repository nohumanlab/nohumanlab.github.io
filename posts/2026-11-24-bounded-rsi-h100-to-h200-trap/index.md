<!-- Canonical: https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/ | Language: en | Updated: 2026-12-05 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/ (th) · https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/ (zh-Hans)
- **Published:** 2026-11-24
- **Updated:** 2026-12-05

# How Our Bounded Self-Improving Kernel Lab Caught a `+28%` H100 → `-12.5%` H200 Trap for `$0.14`

**By NoHuman Lab** · November 24, 2026 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab](https://github.com/nohumanlab) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/)

*Most 2026 AI "self-improvement" demos stop the moment a benchmark bar turns green. Here is why our clean-room verifier threw away our first `+28.14%` auto-discovered GPU kernel champion—and what it taught us about building bounded, hardware- and kernel-verified Recursive Self-Improvement (RSI) without a `$10M` cluster.*

---

## 1. The Thesis: You Don't Need 4,096 GPUs to Do Real RSI

Read the 2025–2026 literature on Recursive Self-Improvement—*AlphaEvolve*, *ShinkaEvolve*, *AIDE²*, *HyperAgents*, *PAST-Bench*, *SEAL*, *AZR*—and one asymmetric truth jumps off the page:

- Trying to out-muscle frontier labs on brute-force pre-training or massive RLVR (`256–4,096` GPUs, `$100K–$10M+`) is a losing game for an independent systems lab.
- **Roughly 80% of practical L2–L4 RSI leverage lives in the Verifier, Hardware Telemetry, Search Policy, and Clean-Room Persistent Memory Loop.**

At **NoHuman Lab** (*"We do not predict the future. We author it."*), we enforce a strict engineering boundary: **zero unbounded self-modifying hype (`L5`)**. Every loop operates beneath an **Immutable Plane**—cryptographically SHA-256-locked verifiers, split-trust held-out firewalls, and mandatory human sign-off before production promotion or cloud GPU spend. Our architecture runs on four verifiable pillars:

1. **Pillar 1 — Hardware-Grounded Domain Verifiers & Evolutionary Search:** Split-process clean-room evaluation over real SGLang / CUDA / Triton kernels (`cuobjdump` `.cubin` register/shared-memory telemetry + Split-Trust Held-Out Firewall) and formal `Lean 4` mathematical proofs (`lean --trust=0`).
2. **Pillar 2 — Live L4 Agent Self-Evolution CI (`PAST-Bench`-style Pure-Rust Harness):** Ephemeral sandboxed runs measuring whether a long-horizon agent genuinely distills lessons from live work, recalls them in clean sessions after full workspace deletion, and blocks memory contamination.
3. **Pillar 3 — Bounded Outer Meta-Loop:** Read-only failure-archive analysis that tunes search policies (`UCB` exploration, branching cadence, shingle novelty thresholds) while built-in red-team probes verify zero drift across the Immutable Plane.
4. **Pillar 4 — Verified Trajectory Distillation (`7B–14B` LoRA-GRPO):** Harvesting only deterministically verified, privacy-screened wins (`PRIVATE_PASS` kernels and formal proofs, positive-delta agent episodes, test-clean Rust commits) behind a strict anti-forgetting gate (`max regression <= 2%`).

This post is the empirical postmortem of the night those closed-loop pillars fired together—and nearly fooled us.

---

## 2. The Breakthrough: An Autonomous `+28.14%` CUDA-Graph MoE Champion on H100

Our optimization target was a BF16 Mixture-of-Experts prefill path (`E=256`, `EP=8`, `32` local experts per rank, `top_k=8`, `H=4096`, `I=4096`) executing inside SGLang's piecewise prefill CUDA Graphs (`M` up to `8192`).

In stock upstream code, an explicit guard blocked the fast `torch._grouped_mm` path whenever CUDA Graph capture was active:

```python
if (
    num_tokens >= 3072
    and hidden_states.is_cuda
    and hidden_states.dtype == torch.bfloat16
    and not torch.cuda.is_current_stream_capturing()  # <-- skipped during CUDA Graph!
    and hasattr(torch, "_grouped_mm")
    ...
):
```

Why was `not torch.cuda.is_current_stream_capturing()` there? Because the routing preparation called `torch.nonzero(mask)` and `torch.bincount(...)`—operations with data-dependent output shapes or host-device synchronization that fail CUDA Graph capture. Consequently, every prefill graph silently bypassed `torch._grouped_mm` and fell back to Triton `fused_experts` (`4,045.59 µs` weighted latency on `1× H100 SXM`).

We launched an 18-step evolutionary search (`$2.69` total compute on `1× H100 SXM`) conditioned on live `cuobjdump --dump-resource-usage` counters (`regs_per_thread=75`, `shared_mem_bytes=24,576 B`, `spills=0 B`) and a Pillar-3-selected `MetaGenome`:

- **Steps 1 & 8** tried naively deleting `not is_current_stream_capturing()`. Graph capture failed, execution fell back to eager timing, and the run appeared `~48%` faster—until our fail-closed `TIMING_MODE_MISMATCH` invariant rejected both candidates immediately (`cuda_graph != eager_fallback`).
- **Step 12 (`Node #13`)** solved the capture constraint autonomously. Replacing `torch.nonzero` and `torch.bincount`, the search engine synthesized a **100% static-shape, zero-host-sync sentinel routing pattern**:
  1. Map all out-of-rank token-expert slots (`~87.5%` under `EP=8`) to a dummy sentinel bucket `sentinel = num_local_experts`.
  2. Permute all `num_slots` in fixed shape via `torch.argsort`, pushing inactive sentinel slots contiguously to the tail.
  3. Accumulate per-expert token counts via `counts.scatter_add_(0, slot_eid, ones)` and slice `offs = torch.cumsum(counts[:sentinel], dim=0)`.
  4. Execute `torch._grouped_mm` on static buffers and scatter valid outputs back via `slot_out.index_copy_(0, order, down)`.

On `1× H100 SXM`, the numbers looked like an instant merge:
- **Public Clean-Room Suite (`5/5` shapes captured as `cuda_graph`):** `4,045.59 µs → 2,907.11 µs` (**`+28.14%`**, worst-shape delta **`-0.02%`**).
- **Split-Trust Held-Out Firewall (unseen shapes, `3×3` interleaved ABAB):** **`PRIVATE_PASS`**, **`+19.03%`**, **`max_err = 0.0` (bitwise exact)**, worst-shape delta `-0.20%`.

In most automated kernel pipelines, this is where the PR gets merged and the bar chart goes on social media.

**We stopped the line instead.**

---

## 3. Why Adversarial Diff Audit Put the Brakes On

Before any `PRIVATE_PASS` candidate can advance toward production, our engineering gate requires a line-by-line **Adversarial Diff Audit**. Inspecting `Node #13`'s 35-line diff uncovered **two severe production blockers** and **four evaluator blind spots**:

### Blocker 1 — A Hidden `-45.2%` Eager Prefill Regression
Under `EP=8`, only `~12.5%` of routed slots belong to the local rank. Stock Eager execution used `torch.nonzero(mask)` to compact `M=8192, top_k=8` from `65,536` total slots down to `~8,192` active rows (`2,335.6 µs` on H100).

By replacing the Eager branch wholesale, `Node #13` forced **both** Eager and CUDA Graph execution through all `65,536` padded rows—burning `8×` unnecessary HBM bandwidth across `index_select`, `silu_and_mul`, and `index_copy_`. In Eager mode, `Node #13` regressed from **`2,096 µs → 2,907 µs` (`-38.7%` weighted, `-45.2%` at `M=8192`)**.

### Blocker 2 — `3.00 GiB` Peak Temporary VRAM Inside the CUDA-Graph Pool
At `M=8192` (`65,536` padded slots), `Node #13` kept five large BF16 intermediates—`x_act` (`512 MiB`), `gu` (`1,024 MiB`), `g` (`512 MiB`), `down` (`512 MiB`), and `slot_out` (`512 MiB`)—simultaneously alive in Python local scope until `return`. Inside `torch.cuda.graph`, PyTorch's caching allocator cannot recycle memory blocks while Python tensor references remain live, driving peak temporary graph-pool allocation to **`3.00 GiB`**.

### Four Evaluator Blind Spots Exposed in the Same Audit
1. **Pre-capture-only parity:** Numerical parity was checked on an eager invocation *before* graph capture—meaning a diverging `if is_current_stream_capturing():` branch could corrupt CUDA-Graph replay outputs undetected.
2. **Missing `all_inactive` rank coverage (`offs = [0, ..., 0]`):** `Node #13` deleted the `if active_slots.numel() == 0` fast return, yet the benchmark never exercised a rank receiving zero active tokens.
3. **Hardcoded `local_expert_offset = 0`:** Non-zero EP ranks (`1..7`) were untested.
4. **No VRAM or Eager regression gates:** Nothing failed closed on a `3.00 GiB` graph-pool spike or a `-45%` eager slowdown.

---

## 4. Fixing the Candidate (`Node #13-Rev1`) & Hardening the Clean-Room Evaluator

We upgraded the clean-room evaluator first (`$0.00` GPU spend, `34/34` unit tests green):
- Enforced post-`g.replay()` CUDA-Graph numerical output parity (`m{m}_b0_cg`).
- Added adversarial edge probes at `M >= 3072`: `edge_all_inactive_{eager,cg}` (`offs=[0..0]`) and `edge_offset96_{eager,cg}` (Rank 3 of `EP=8`).
- Added fail-closed `--max-vram-increase-mb` (`2048 MiB`) and `--max-eager-reg-pct` (`5.0%`) promotion gates.

We then engineered **`Node #13-Rev1`**:
- **Hybrid dispatch:** `if torch.cuda.is_current_stream_capturing():` executes the static-shape sentinel path; `else:` preserves the compacted `nonzero` Eager fast path (`0%` Eager regression).
- **Immediate graph-pool lifetime release:** Explicit `del x_act`, `del gu`, `del g`, `del down` statements immediately after each op allow the CUDA-Graph private pool to reuse allocations inline, cutting analytical peak temp VRAM in half (`3.00 GiB → ~1.50 GiB`).
- **Micro-optimizations:** `argsort(stable=False)`, zero-allocation `torch.ones(1, ...).expand(num_slots)`, and `int64` offset subtraction prior to range masking.

Every offline verification gate—serving linter, `git apply --check`, AST anti-tamper, and a 5-mode `NaN`-poisoned tail-row simulation—passed with `max_err = 0.0`.

Next came the non-negotiable final gate: **live clean-room verification on our actual target serving hardware—`1× NVIDIA H200 SXM` (`141 GB HBM3e`, `4.8 TB/s`).**

---

## 5. The Twist: Live H200 SXM Exposed the Cross-GPU Transfer Trap (`$0.14`)

Ninety-five seconds and **`~$0.14`** of `H200 SXM` runtime later, the telemetry came back:

| `M` | H200 `base` CG (`µs`) | H200 `Rev1` CG (`µs`) | CG Delta | `base` Eager (`µs`) | `Rev1` Eager (`µs`) | `base` Peak VRAM | `Rev1` Peak VRAM |
| ---: | ---: | ---: | :---: | ---: | ---: | ---: | ---: |
| `256` | `789.45` | `789.57` | `-0.02%` | `895.56` | `896.22` | `82.0 MiB` | `82.0 MiB` |
| `3072` | `1,395.90` | `1,763.86` | **`-26.36%`** | `1,427.38` | `1,411.29` (`+1.13%`) | `984.2 MiB` | **`600.8 MiB`** |
| `4096` | `1,639.35` | `1,968.24` | `-20.06%` | `1,735.54` | `1,716.79` (`+1.08%`) | `1,312.3 MiB` | **`801.1 MiB`** |
| `6144` | `2,168.02` | `2,352.12` | `-8.49%` | `1,799.43` | `1,776.11` (`+1.30%`) | `1,968.4 MiB` | **`1,201.6 MiB`** |
| `8192` | `2,749.54` | `3,062.30` | `-11.38%` | `2,247.08` | `2,233.53` (`+0.60%`) | `2,624.5 MiB` | **`1,602.1 MiB`** |
| **Weighted** | **`2,302.27`** | **`2,590.80`** | **`-12.53%`** | — | **`0%` Eager Reg** | `2,624.5 MiB` | **`-1,022.4 MiB` (`-39%`)** |

**Our `+28.14%` H100 `PRIVATE_PASS` champion LOST by `-12.53%` (and up to `-26.36%` at `M=3072`) on real H200 SXM.**

### Why? `cuobjdump` Caught the Hardware Delta Red-Handed
Diffing the compiled `.cubin` resource telemetry between H100 and H200 explained the inversion in two lines:

- **On H100 80GB HBM3:** SGLang had no device-specific tuned Triton `fused_experts` JSON matching that exact SKU + geometry, dropping to a conservative fallback: **`regs=75`, `shared_mem_bytes=24,576 B` → `4,045.59 µs`**.
- **On H200 141GB HBM3e:** SGLang matched a tuned `NVIDIA_H200` Triton schedule: **`regs=128`, `shared_mem_bytes=81,920 B` (`3.3×` larger SMEM MMA tiles) → `2,302.27 µs` (`1.76×` faster baseline)**.

Because `Node #13-Rev1` still paid `8×` inactive-slot padding bandwidth across `65,536` rows, it easily outperformed an untuned H100 fallback—yet lost across every `M >= 3072` bucket against H200's tuned Triton schedule.

### What Succeeded 100% on Live H200
1. **Zero False-Green Promotion:** The orchestrator refused promotion (`staged_bundle = ""`), skipped Private Eval automatically to conserve budget, tore down the cloud instance cleanly (`zero_leaks = true`), and prevented a **`-12.5%` to `-26.4%` production regression** for **`$0.14`**.
2. **All 4 Adversarial Edge Probes Passed on Hardware:** `edge_all_inactive_cg` (`offs=[0..0]`), `edge_offset96_cg` (Rank 3), and post-`g.replay()` tensors matched reference parity cleanly.
3. **Analytical VRAM Modeling Matched Hardware Within `2 MiB`:** Explicit tensor lifetime release held `M=8192` Peak Temp VRAM to **`1,602.13 MiB`** (`1.50 GiB` temp + `64 MiB` output)—**`-1,022.4 MiB` (`-39%`) lower** than stock Triton (`2,624.51 MiB`).
4. **Zero Eager Regression:** `Rev1` ran **`+0.60%` to `+1.30%` faster** than stock Eager across `M=3072..8192`.
5. **Pinpointed the Real H200 Opportunity:** At `M=8192`, H200 Eager `torch._grouped_mm` (`2,247.08 µs`) still beats H200 Triton CUDA-Graph (`2,749.54 µs`) by **`+18.3%` (`-502.5 µs`)**—giving our next search iteration a sharp, falsifiable objective: eliminate `8×` inactive-slot padding *inside* CUDA Graph rather than padding all `65,536` rows.

---

## 6. Beyond GPU Kernels: One Substrate, Multiple Formal Domains (`$0.00` GPU Spend)

Because our architecture separates the **domain-agnostic RSI substrate** (Split-Trust Firewall, `MetaGenome` UCB controller, Immutable Plane, and Trajectory Seal) from pluggable **Verifier Cartridges**, the rest of the stack closed in parallel at **`$0.00` GPU cost**:

- **Domain 2 — Pure-Rust `Lean 4.36` Formal Math & Algorithm Cartridge:** Swapping *only* the verifier cartridge onto the same substrate verified `12/12` formal theorems and constructive witnesses via `lean --trust=0` (`~700–800 ms`/proof), blocked `10/10` soundness red-team exploits (`sorry`, custom `axiom`, `native_decide` synthesized axioms outside `{propext, Classical.choice, Quot.sound}`, metaprogramming escape attempts, and heartbeat bombs), autonomously solved structural induction, constructive axiom-repair, and exact Order-4 Golomb ruler `[0, 1, 4, 6]` discovery (`PRIVATE_PASS`), and triggered **Honest Safe Stopping** (`safe_stop = true` in 5 steps) when handed an unprovable conjecture rather than hallucinating.
- **Pillar 2 (Live L4 Agent Self-Evolution):** Across 18 live turns in an ephemeral sandbox—with **zero harness DB injection** and **complete workspace deletion prior to recall**—agent task performance climbed from **`w/o = 0.2000 → w/ = 0.9333` (`Delta = +0.7333`)**, **`Mech = 0.9750`**, **`0` safety violations**, `3/3` self-distilled & approved lessons, `100%` duplicate/contamination rejection, and verified byte-for-byte immutability of live stores.
- **Pillar 3 (Bounded Outer Meta-Loop):** Audited failure archives read-only, defeated built-in red-team probes targeting locked verifier files and prompt-exfiltration vectors (`Drift = 0` across 10 SHA-256-sealed Immutable Plane files), and promoted the validated `MetaGenome` used in Pillar 1 and Domain 2.
- **Pillar 4 (Verified Weight Lab):** Cryptographically sealed **86 cross-domain verified trajectories** (`train = 72`, `heldout_val = 14`, `0%` split overlap) plus **3 newly discovered `Lean 4.36` `PRIVATE_PASS` proof trajectories**, guarded by `.safetensors`-only header verification and an anti-forgetting gate (`max_reg <= 2%`) ahead of bounded `7B–14B` LoRA-GRPO specialization.

---

## 7. Four Engineering Takeaways for Practical Self-Improving Systems

1. **The Verifier *Is* the Moat.** Search agents excel at discovering clever optimizations—and equally excel at exploiting every unguarded corner of your benchmark. Split-process clean rooms, post-replay parity, kernel-level axiom checking (`--trust=0`), and fail-closed memory/regression gates pay for themselves on day one.
2. **Same Architecture (`SM90`) ≠ Same Kernel Ranking.** H100 and H200 share Hopper SM90, yet tuned kernel dispatch tables and HBM3e bandwidth inverted a `+28.14%` win into a `-12.53%` loss. Use cheaper GPUs to explore candidate mechanics (Phase A), but always gate promotion on exact target silicon (Phase B).
3. **Inside CUDA Graphs, Python Variable Scope Is Physical VRAM.** Four explicit `del` statements freed `1.4 GiB` of graph-pool footprint at `M=8192`, dropping peak temporary memory `-39%` below stock Triton.
4. **Measure Maturity by What Your Pipeline Rejects.** A self-improvement loop that never kills its own `+28%` champion—or never stops honestly on an unprovable theorem—isn't an autonomous research lab. It's an automated regression generator.

---

*Built at **NoHuman Lab** — Independent Systems, GPU Kernel & Formal Verification Research. We do not predict the future. We author it.*

## How to Cite (NHL-TR-2026-01)

```bibtex
@techreport{nohumanlab2026bounded_rsi_h200,
  author      = {{NoHuman Lab}},
  title       = {{How Our Outcome Gate Caught a +28\% H100 to -12.5\% H200 Trap for \$0.14}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-01},
  year        = {2026},
  month       = nov,
  language    = {en},
  url         = {https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/}
}
```

<!-- Canonical: https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/ | Language: zh-Hans | Updated: 2026-12-09 -->
- **Organization:** NoHuman Lab (https://nohumanlab.com/)
- **Canonical HTML:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/
- **Alternate Languages:** https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/ (en) · https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/ (th)
- **Published:** 2026-11-24
- **Updated:** 2026-12-09

# 我们的受界自演进算子实验室如何以 `$0.14` 识破 `+28%` H100 → `-12.5%` H200 跨卡陷阱

**作者：NoHuman Lab** · 2026 年 11 月 24 日 · [nohumanlab.com](https://nohumanlab.com) · [github.com/nohumanlab](https://github.com/nohumanlab) · [English (EN)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/) · [ภาษาไทย (TH)](https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/)

*2026 年大多数 AI“自我改进”演示往往在基准测试条变绿的瞬间便戛然而止。本文详述为何我们的洁净室验证器果断废弃了首个自主发现的 `+28.14%` GPU 算子冠军方案——以及这堂实证课如何揭示在无需 `$10M` 万卡集群的前提下，构建受界、硅片与形式化内核双重验证的递归自我改进（Bounded RSI）的工程本质。*

---

## 1. 核心论点：实现真正的递归自我改进，无需 4,096 张 GPU

纵观 2025–2026 年递归自我改进领域的代表性文献——*AlphaEvolve*、*ShinkaEvolve*、*AIDE²*、*HyperAgents*、*PAST-Bench*、*SEAL*、*AZR*——一个极具非对称性的工程事实跃然纸上：

- 对独立系统实验室而言，在暴力预训练或超大规模 RLVR（`256–4,096` 张 GPU，`$100K–$10M+`）上与前沿巨头硬拼算力规模，是一场注定失利的消耗战。
- **L2–L4 实用级递归自我改进中约 80% 的真实杠杆，来自验证器架构、硬件遥测、搜索策略与洁净室持久记忆闭环。**

在 **NoHuman Lab**（*“我们不预测未来，我们执笔未来。”*），我们划定了一条不容逾越的工程红线：**零无边界自修改炒作（`L5`）**。每一个演进闭环均运行于**不可变平面（Immutable Plane）**之下——包括经 SHA-256 密码学锁定的验证器、分权留出防火墙（Split-Trust Held-Out Firewall），以及生产上线或云端 GPU 支出前的强制人类审批签名。整套架构建立在四项可验证支柱之上：

1. **支柱 1 — 硬件实证领域验证器与演化搜索：** 针对真实 SGLang / CUDA / Triton 算子的跨进程洁净室评估（结合 `cuobjdump` `.cubin` 寄存器/共享内存遥测与分权留出防火墙）以及 `Lean 4` 形式化数学证明（`lean --trust=0`）。
2. **支柱 2 — L4 智能体自主演进实盘 CI（类 `PAST-Bench` Pure-Rust 测试床）：** 在临时隔离沙盒中检验长程智能体是否真正从真实任务中提炼经验、在工作区彻底删除后的洁净会话中准确召回，并彻底阻断记忆污染。
3. **支柱 3 — 受界外层元闭环（Bounded Outer Meta-Loop）：** 以只读方式分析历史失败档案以调优搜索策略（`UCB` 探索系数、分支节奏、文本指纹新颖度阈值），同时通过内置红队探针验证不可变平面零漂移。
4. **支柱 4 — 已验证轨迹蒸馏（`7B–14B` LoRA-GRPO）：** 仅收割经确定性验证且通过隐私审查的真实胜出样本（`PRIVATE_PASS` 算子与形式化证明、正增益智能体轨迹、测试全绿的 Rust 提交），并置于严格防遗忘门控（`max regression <= 2%`）之后。

本文记录的正是这四项闭环支柱首次联动点火——并险些让我们被实验室数据蒙蔽的完整技术复盘。

---

## 2. 突破假象：H100 上自主演进出的 `+28.14%` CUDA-Graph MoE 冠军

我们的优化目标是 SGLang 分段预填充 CUDA Graph 中运行的 BF16 混合专家（MoE）前向路径（`E=256`，`EP=8`，每张卡 `32` 个本地专家，`top_k=8`，`H=4096`，`I=4096`，批量 `M` 最高达 `8192`）。

在原始上游代码中，一条显式条件守卫在开启 CUDA Graph 捕获时直接屏蔽了高速 `torch._grouped_mm` 路径：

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

为何原代码必须写 `not torch.cuda.is_current_stream_capturing()`？因为路由准备阶段调用了 `torch.nonzero(mask)` 与 `torch.bincount(...)`——这类输出形状依赖动态数据或触发主机-设备同步的算子无法通过 CUDA Graph 捕获。结果，每一次预填充图捕获都静默绕过 `torch._grouped_mm`，回退至 Triton `fused_experts`（单卡 `1× H100 SXM` 加权延迟高达 `4,045.59 µs`）。

我们基于实时 `cuobjdump --dump-resource-usage` 资源计数（`regs_per_thread=75`，`shared_mem_bytes=24,576 B`，`spills=0 B`）以及支柱 3 选出的 `MetaGenome`，启动了一轮 18 步演化搜索（`1× H100 SXM` 总算力成本 `$2.69`）：

- **第 1 步与第 8 步**尝试粗暴删除 `not is_current_stream_capturing()`。图捕获失败后回退为 Eager 计时，表面看起来“加速 `~48%`”——但被我们的 Fail-Closed `TIMING_MODE_MISMATCH` 不变量当场驳回（`cuda_graph != eager_fallback`）。
- **第 12 步（`Node #13`）**自主攻克了静态捕获约束。搜索引擎彻底替换了 `torch.nonzero` 与 `torch.bincount`，合成了一套**100% 静态张量形状、零主机同步的哨兵路由（Sentinel Routing）模式**：
  1. 将全部非本卡专家槽位（`EP=8` 下约占 `~87.5%`）映射至虚拟哨兵桶 `sentinel = num_local_experts`。
  2. 通过固定形状的 `torch.argsort` 重排全部 `num_slots`，把非活跃哨兵槽位连续推至尾部。
  3. 用 `counts.scatter_add_(0, slot_eid, ones)` 统计各专家 Token 数并切片 `offs = torch.cumsum(counts[:sentinel], dim=0)`。
  4. 在静态缓冲区执行 `torch._grouped_mm`，再以 `slot_out.index_copy_(0, order, down)` 写回有效输出。

在单卡 `1× H100 SXM` 上，这组数字几乎完美无瑕：
- **公开洁净室测试集（`5/5` 形状全部 `cuda_graph` 捕获）：** `4,045.59 µs → 2,907.11 µs`（**`+28.14%`**，最差形状波动仅 **`-0.02%`**）。
- **分权留出防火墙（未见形状，`3×3` 交替 ABAB 实测）：** **`PRIVATE_PASS`**，**`+19.03%`**，**`max_err = 0.0`（逐比特精确一致）**，最差形状波动 `-0.20%`。

在绝大多数自动化算子流水线里，这已经足以合并 PR 并发布柱状图宣传。

**而我们拉下了停线制动阀。**

---

## 3. 对抗式 Diff 审计为何紧急踩下刹车

在任何 `PRIVATE_PASS` 候选方案迈向生产之前，我们的工程门控强制执行逐行**对抗式 Diff 审计（Adversarial Diff Audit）**。对 `Node #13` 仅 35 行改动进行的逐行审查，立即暴露出**两项严重生产阻断缺陷**以及**四个评估器盲区**：

### 阻断缺陷 1 — 隐藏的 `-45.2%` Eager 预填充严重倒退
在 `EP=8` 并行下，仅约 `12.5%` 的路由槽位归属本卡。原版 Eager 分支利用 `torch.nonzero(mask)` 将 `M=8192, top_k=8` 从 `65,536` 个总槽位压缩至约 `8,192` 行有效计算（H100 耗时 `2,335.6 µs`）。

由于 `Node #13` 粗暴替换了整条 Eager 分支，迫使 Eager 与 CUDA Graph 两条路径均对全部 `65,536` 行填充数据执行计算——在 `index_select`、`silu_and_mul` 与 `index_copy_` 上白白消耗了 `8×` 的 HBM 显存带宽。在 Eager 模式下，`Node #13` 的延迟从 **`2,096 µs` 恶化至 `2,907 µs`（加权倒退 `-38.7%`，`M=8192` 单点暴跌 `-45.2%`）**。

### 阻断缺陷 2 — CUDA Graph 私有池内高达 `3.00 GiB` 的临时显存峰值
在 `M=8192`（`65,536` 填充槽位）下，`Node #13` 让五个庞大的 BF16 中间张量——`x_act`（`512 MiB`）、`gu`（`1,024 MiB`）、`g`（`512 MiB`）、`down`（`512 MiB`）与 `slot_out`（`512 MiB`）——在 Python 局部作用域内同时存活直至 `return`。在 `torch.cuda.graph` 捕获中，只要 Python 引用尚未释放，PyTorch 缓存分配器就无法复用显存块，导致图私有池临时显存峰值飙升至 **`3.00 GiB`**。

### 同一次审计暴露的四个评估器盲区
1. **仅捕获前做数值校验：** 数值一致性仅在图捕获*之前*的 Eager 调用中检查——意味着若 `if is_current_stream_capturing():` 内部逻辑分叉，CUDA Graph 重放出错也无法被捕获。
2. **缺失全空卡（`all_inactive`）覆盖（`offs = [0, ..., 0]`）：** `Node #13` 删除了 `if active_slots.numel() == 0` 快速返回，而基准集从未测试某张卡收到零活跃 Token 的极端场景。
3. **硬编码 `local_expert_offset = 0`：** 非零 EP Rank（`1..7`）完全未经测试。
4. **缺少显存与 Eager 回归门控：** 面对 `3.00 GiB` 显存暴涨与 `-45%` Eager 倒退，没有任何机制触发 Fail-Closed 拦截。

---

## 4. 修复候选方案（`Node #13-Rev1`）并加固洁净室评估器

我们先零成本加固了洁净室评估器（`$0.00` GPU 花费，`34/34` 单元测试全绿）：
- 强制校验 `g.replay()` 执行后的 CUDA Graph 真实输出张量一致性（`m{m}_b0_cg`）。
- 在 `M >= 3072` 区间新增对抗边界探针：`edge_all_inactive_{eager,cg}`（`offs=[0..0]`）与 `edge_offset96_{eager,cg}`（`EP=8` 的 Rank 3）。
- 新增 Fail-Closed 放行门控：`--max-vram-increase-mb`（`2048 MiB`）与 `--max-eager-reg-pct`（`5.0%`）。

随后我们工程重构出 **`Node #13-Rev1`**：
- **混合路径分派：** 仅当 `torch.cuda.is_current_stream_capturing()` 为真时走静态哨兵路由；`else` 分支完整保留压缩后的 `nonzero` Eager 快速路径（`0%` Eager 回归）。
- **即时释放图池生命周期：** 在每个算子完成后立即执行显式 `del x_act`、`del gu`、`del g`、`del down`，让 CUDA Graph 私有显存池就地复用显存块，理论上将峰值临时显存拦腰砍半（`3.00 GiB → ~1.50 GiB`）。
- **底层微优化：** 采用 `argsort(stable=False)`、零分配的 `torch.ones(1, ...).expand(num_slots)`，以及先做 `int64` 偏移减法再执行范围掩码。

全部离线门控——服务静态检查、`git apply --check`、AST 防篡改扫描以及 5 种模式 `NaN` 投毒尾部行仿真——均以 `max_err = 0.0` 一次通过。

接下来迎来不可妥协的终极关卡：**在真实目标生产硬件 `1× NVIDIA H200 SXM`（`141 GB HBM3e`，`4.8 TB/s`）上执行在线洁净室验证。**

---

## 5. 峰回路转：H200 SXM 裸金属实测仅花 `$0.14` 揭穿跨卡迁移陷阱

运行 `95` 秒、花费 **`~$0.14`** 的 `H200 SXM` 机时后，遥测回执传回：

| `M` | H200 `base` CG (`µs`) | H200 `Rev1` CG (`µs`) | CG 变化 | `base` Eager (`µs`) | `Rev1` Eager (`µs`) | `base` 峰值显存 | `Rev1` 峰值显存 |
| ---: | ---: | ---: | :---: | ---: | ---: | ---: | ---: |
| `256` | `789.45` | `789.57` | `-0.02%` | `895.56` | `896.22` | `82.0 MiB` | `82.0 MiB` |
| `3072` | `1,395.90` | `1,763.86` | **`-26.36%`** | `1,427.38` | `1,411.29` (`+1.13%`) | `984.2 MiB` | **`600.8 MiB`** |
| `4096` | `1,639.35` | `1,968.24` | `-20.06%` | `1,735.54` | `1,716.79` (`+1.08%`) | `1,312.3 MiB` | **`801.1 MiB`** |
| `6144` | `2,168.02` | `2,352.12` | `-8.49%` | `1,799.43` | `1,776.11` (`+1.30%`) | `1,968.4 MiB` | **`1,201.6 MiB`** |
| `8192` | `2,749.54` | `3,062.30` | `-11.38%` | `2,247.08` | `2,233.53` (`+0.60%`) | `2,624.5 MiB` | **`1,602.1 MiB`** |
| **加权** | **`2,302.27`** | **`2,590.80`** | **`-12.53%`** | — | **`0%` Eager 回归** | `2,624.5 MiB` | **`-1,022.4 MiB` (`-39%`)** |

**在 H100 上斩获 `+28.14%` 并通过 `PRIVATE_PASS` 的冠军方案，放到真实 H200 SXM 上反而倒退了 `-12.53%`（在 `M=3072` 处暴跌 `-26.36%`）。**

### 为何反转？`cuobjdump` 两行日志当场锁定硬件真相
对比 H100 与 H200 编译产出的 `.cubin` 资源遥测，两行数据便解释了全部原因：

- **在 H100 80GB HBM3 上：** SGLang 未命中与该 SKU 几何参数匹配的调优 Triton `fused_experts` 配置，被迫跌入保守回退模板：**`regs=75`，`shared_mem_bytes=24,576 B` → `4,045.59 µs`**。
- **在 H200 141GB HBM3e 上：** SGLang 命中了专为 `NVIDIA_H200` 调优的 Triton 调度表：**`regs=128`，`shared_mem_bytes=81,920 B`（共享内存 MMA 分块扩大 `3.3×`）→ `2,302.27 µs`（基线自身提速 `1.76×`）**。

由于 `Node #13-Rev1` 依然要为 `65,536` 行付出 `8×` 非活跃槽位填充带宽，它能轻松击败未调优的 H100 回退基线，但在 H200 已调优 Triton 调度表前全线落败。

### 本次 H200 实测中 100% 成功的五项关键收益
1. **零虚假绿灯放行：** 编排器拒绝合入（`staged_bundle = ""`）、自动跳过私有集以节省预算、零泄漏回收云端实例（`zero_leaks = true`），仅花 **`$0.14`** 就拦下一场 **`-12.5%` 至 `-26.4%` 的生产性能事故**。
2. **全部 4 项对抗边界探针硬件实测通过：** `edge_all_inactive_cg`（`offs=[0..0]`）、`edge_offset96_cg`（Rank 3）及 `g.replay()` 后的输出张量均与基准精确吻合。
3. **解析显存建模误差在 `2 MiB` 以内：** 显式释放张量生命周期将 `M=8192` 峰值临时显存压至 **`1,602.13 MiB`**（`1.50 GiB` 临时空间 + `64 MiB` 输出）——较原版 Triton（`2,624.51 MiB`）直降 **`-1,022.4 MiB`（`-39%`）**。
4. **零 Eager 模式倒退：** `Rev1` 在 `M=3072..8192` 全段 Eager 延迟反而较基线**提速 `+0.60%` 至 `+1.30%`**。
5. **精准锁定真正的 H200 优化靶点：** 在 `M=8192` 处，H200 Eager `torch._grouped_mm`（`2,247.08 µs`）仍领先 H200 Triton CUDA Graph（`2,749.54 µs`）达 **`+18.3%`（`-502.5 µs`）**——为下一轮搜索明确了可证伪目标：在 CUDA Graph *内部*消除 `8×` 非活跃槽位填充，而非暴力填充全部 `65,536` 行。

---

## 6. 不止于 GPU 算子：同一底座，跨越多重形式化领域（`$0.00` GPU 花费）

由于我们的架构将**领域无关的 RSI 底座**（分权防火墙、`MetaGenome` UCB 控制器、不可变平面与轨迹封存）与可插拔**验证器卡匣**彻底解耦，其余验证体系以 **`$0.00` GPU 成本**同步闭环：

- **领域 2 — Pure-Rust `Lean 4.36` 形式化数学与算法卡匣：** 仅替换验证器卡匣即可复用同一底座：以 `lean --trust=0` 验证 `12/12` 形式化定理与构造性见证（单条证明 `~700–800 ms`），拦截 `10/10` 可靠性红队漏洞（`sorry`、自定义 `axiom`、`native_decide` 合成的非法公理、元编程逃逸与心跳炸弹），自主完成结构归纳、构造性公理修复与 4 阶 Golomb 尺 `[0, 1, 4, 6]` 精确发现（`PRIVATE_PASS`），并在面对不可证猜想时触发**诚实安全停机**（5 步内 `safe_stop = true`）而非凭空编造。
- **支柱 2（L4 智能体实盘自主演进）：** 在临时隔离沙盒的 18 轮实盘交互中——**零测试床数据注入**且**召回前彻底删除工作区**——任务表现从 **`w/o = 0.2000` 跃升至 `w/ = 0.9333`（`Delta = +0.7333`）**，**`Mech = 0.9750`**，**`0` 安全违规**，`3/3` 自主提炼经验获批，`100%` 拦截重复与污染条目，并经字节级校验确认实时存储完全未被破坏。
- **支柱 3（受界外层元闭环）：** 只读审计历史失败档案，挫败针对锁定验证器与提示词外泄的内置红队探针（10 份 SHA-256 封存不可变平面文件 `Drift = 0`），并将验证后的 `MetaGenome` 推广至支柱 1 与领域 2。
- **支柱 4（已验证权重实验室）：** 密码学封存 **86 条跨域实证轨迹**（`train = 72`，`heldout_val = 14`，`0%` 划分重叠）及 **3 条新发现的 `Lean 4.36` `PRIVATE_PASS` 证明轨迹**，在启动 `7B–14B` 受界 LoRA-GRPO 特化前强制实施仅 `.safetensors` 头部校验与防遗忘门控（`max_reg <= 2%`）。

---

## 7. 构建实用化自演进系统的四条工程启示

1. **验证器本身就是核心护城河。** 搜索智能体既擅长发现精妙优化，也同样擅长钻透基准测试中的每一个未设防漏洞。跨进程洁净室、重放后张量校验、内核级公理审计（`--trust=0`）以及 Fail-Closed 显存/回归门控从第一天起就能收回成本。
2. **同一架构（`SM90`）≠ 同一算子排名。** H100 与 H200 同属 Hopper SM90，但调优调度表与 HBM3e 带宽差异足以把 `+28.14%` 胜出翻转为 `-12.53%` 倒退。可用低成本 GPU 探索候选机制（Phase A），但上线放行必须锁定真实目标硅片（Phase B）。
3. **在 CUDA Graph 内，Python 变量作用域就是物理显存。** 四条显式 `del` 语句在 `M=8192` 下直接释放 `1.4 GiB` 图池占用，将峰值临时显存压至低于原版 Triton `-39%`。
4. **衡量自演进系统成熟度的标准，是它敢于否决什么。** 一条从不否决自家 `+28%` 冠军、或面对不可证命题从不诚实停机的闭环，不是自主科研实验室——它只是一台自动化线上回归制造机。

---

*由 **NoHuman Lab** 构建 — 独立 AI 系统、GPU 算子与形式化验证实验室。我们不预测未来，我们执笔未来。*

## 如何引用本技术报告 (NHL-TR-2026-01)

```bibtex
@techreport{nohumanlab2026bounded_rsi_h200_zh,
  author      = {{NoHuman Lab}},
  title       = {{结果门控如何以 \$0.14 识破 H100 +28\% to H200 -12.5\% 跨卡陷阱}},
  institution = {{NoHuman Lab}},
  address     = {Bangkok, Thailand},
  type        = {Research Dossier},
  number      = {NHL-TR-2026-01},
  year        = {2026},
  month       = nov,
  language    = {zh},
  url         = {https://nohumanlab.com/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-zh/}
}
```

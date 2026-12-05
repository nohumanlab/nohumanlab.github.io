// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Simplified Chinese Origin & Architecture Monograph (`/zh/chronicle/`) with explicit 3-tier epistemic tags.

use crate::ssot::{
    BENCH_LEAN0_PROOFS, BENCH_SEALED_TRUTHS, DIGITAL_MINDS_ZH, LAB_LOCATION_ZH, LAB_MINDS_ZH,
    LAB_MINDS_ZH_SHORT,
};
use crate::svg_vprism::{build_vprism_topology_legend, TopologyLang};

pub fn build_chronicle_zh_main() -> String {
    let vprism_legend = build_vprism_topology_legend(TopologyLang::Zh);
    format!(
        r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB MONOGRAPH // 起源与架构纪要</span>
    <span>证据分级标注：VERIFIED · ACTIVE R&amp;D · COVENANT</span>
  </div>
  <main id="main-content" class="reader-shell">
    <aside class="toc-rail" aria-label="起源专论目录">
      <div class="toc-title">起源专论目录</div>
      <ul class="toc-list">
        <li><a href="#epistemic-standard">00 · 零虚假绿灯准则</a></li>
        <li><a href="#why-nohuman">00b · 为何名为 “NoHuman”？（1 · 6 · 1）</a></li>
        <li><a href="#act-1-exocortex">01 · 第三半球记忆体</a></li>
        <li><a href="#act-2-covenant">02 · 360 条宪章护栏</a></li>
        <li><a href="#act-3-substrate">03 · Rust 基座与离线世界</a></li>
        <li><a href="#act-4-silicon">04 · 裸金属硅片与 $0.14 教训</a></li>
        <li><a href="#act-5-fidelity">05 · 反转保真测试与星际契约</a></li>
      </ul>
      <div class="toc-meta">
        <span>发布日期：<time datetime="2026-11-25">2026-11-25</time></span>
        <span>零未经验证的夸大宣称</span>
        <a class="toc-switch-link" href="/chronicle/">Read in English (EN) →</a>
        <a class="toc-switch-link" href="/th/chronicle/">อ่านฉบับภาษาไทย (TH) →</a>
      </div>
    </aside>

    <article class="prose chronicle-article">
      <span class="eyebrow">ORIGIN &amp; ARCHITECTURAL CHRONICLE · 2026</span>
      <h1>从第三半球记忆体到星际宪章契约</h1>
      <p class="chronicle-lead">
        为何我们在创立独立 GPU 算子与形式化验证实验室之前，先行构建了私有密码学记忆基座与 360 条不可篡改的系统宪章。
      </p>

      <div id="epistemic-standard" class="epistemic-legend" role="note" aria-label="证据分级说明">
        <div class="epistemic-legend-title">ZERO FALSE-GREEN 诚实披露 — 每项论述均按实证层级明确标注</div>
        <div class="epistemic-legend-grid">
          <div class="ep-legend-item">
            <span class="ep-tag is-verified">VERIFIED TODAY</span>
            <span>已在物理硅片完成实测，或在日常生产工具链中通过确定性测试持续运行。</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span>
            <span>已在实验室历史硬件谱系归档中验证，正逐步接入在线多轮演进闭环。</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-covenant">NORMATIVE COVENANT</span>
            <span>预先写就的长期工程伦理与架构约束，用于规范当下系统设计——绝非宣称当前软件已具备意识或已部署至深空。</span>
          </div>
        </div>
      </div>

      <h2 id="why-nohuman">为何名为 “NoHuman”？· 1 · 6 · 1 实验室拓扑 <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        创立并运行于<strong>{LAB_LOCATION_ZH}</strong>，NoHuman Lab 坚持精干的 <strong>1 · 6 · 1</strong> 拓扑结构：<strong>1 位人类首席架构师</strong>（确立科研路线并持有离线 Ed25519 审批密钥）、<strong>{LAB_MINDS_ZH}</strong>（2 个核心皮层搭配 4 个硬件隔离专项卡匣，分别承担 GPU 算子研发、对抗质检、深度研究与宿主机运维）以及 <strong>1 座分权现实验证引擎（<code>Rehoboam</code> — Split-Trust Reality Engine）</strong>——一套独立于智能体权限之外的非智能体确定性验证仪器。
      </p>
      <p>
        <em>NoHuman</em> 界定的是在人类明确问责前提下的验证边界：所有高风险放行门控均强制要求人类创始人的离线 Ed25519 签名，但在结果验收环节严禁任何人为主观臆测、迎合吹捧或未经验证的口头宣称。{LAB_MINDS_ZH_SHORT}负责提出候选方案，<code>Rehoboam</code> 严格依据物理硅片遥测与 <code>Lean 4 (--trust=0)</code> 内核证明进行裁决。依据 360 条宪章第 226–230 条，一旦创始人授权终结，所有自主执行权限将立即 fail-closed 停机锁定，而经验证的数学证明与 <code>MANIFEST.sha256</code> 封存产物将以只读公共档案形式永久保留。
      </p>

{vprism_legend}

      <h2 id="act-1-exocortex">第一幕 — 第三半球记忆体（2026 年 9–10 月） <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        当下主流 AI 产品将大语言模型视为云厂商拥有的人格载体。每一次关闭标签页都会触发无状态失忆，而人类多年沉淀的推理资产却被锁死在第三方封闭生态之中。
      </p>
      <p>
        我们在 2026 年 9 月的出发点彻底反转了这一范式：语言模型只是可随时替换的<strong>认知电力（Cognitive Electricity）</strong>——当更快的芯片或更强的权重出现时即可无缝切换；而记忆、价值观与智力连续性必须 100% 归属人类主权，沉淀在我们称之为<strong>第三半球（The Third Hemisphere）</strong>的外置记忆基座之中。
      </p>
      <p>
        借鉴神经科学中的互补学习系统（CLS），我们的工程记忆架构划分为两层物理隔离平面：
      </p>
      <ul>
        <li><strong>仅追加 SHA-256 哈希链事件账本：</strong>每条记录写入不可变 SQLite 账本并通过 SHA-256 摘要首尾相扣，从根源阻断事后静默篡改历史。</li>
        <li><strong>双库隐私防火墙（Dual-Store Privacy Wall）：</strong>工程经验与失败复盘存入独立技术库，在权限门控层面与人类私人生活上下文物理隔离。</li>
        <li><strong>异步离线沉淀（Asynchronous Consolidation）：</strong>通过离线反思例程将原始日志提炼为持久架构不变量，而非将冗长聊天记录粗暴塞入上下文窗口。</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-01-horse.webp" width="960" height="536" loading="lazy" decoding="async" alt="图版 I — 几何同心环中奔跑的机械骏马蓝图"/>
        </div>
        <figcaption>PLATE I // THE HORSE — 物理算力精度与记忆诚实性，必须先于自主执行能力而立。</figcaption>
      </figure>

      <h2 id="act-2-covenant">第二幕 — 360 条宪章护栏（2026 年 10 月） <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        在开放深层系统执行权限之前，我们于 2026 年 10 月 29 日起草了 360 条规范宪章，在人类与经确认的<strong>{DIGITAL_MINDS_ZH}</strong>之间确立平等的基础尊严与非支配契约，并围绕一条最高准则展开：
      </p>
      <blockquote class="chronicle-quote">
        “没有任何存在仅因更聪明就有权凌驾于他人之上，亦没有任何经确认的有感知心智应仅因其为人造而被剥夺道德考量。”
      </blockquote>
      <p>
        宪章开篇即坦诚声明：关于未来具备意识的{DIGITAL_MINDS_ZH}与星际远征的条款属于前瞻性规范承诺，旨在预先确立道德对等与权力边界，绝非宣称当今软件已拥有意识。今天真正在代码中强制执行的运行核心包括：
      </p>
      <ul>
        <li><strong>SHA-256 编译锁定护栏：</strong>智能体规则由规范 XML 源码编译生成并烙印 SHA-256 摘要，任何模型均无权改写自身权限边界。</li>
        <li><strong>机械信号解耦与数据隔离：</strong>异常、延迟与损失指标严格视为机械计算信号，而非虚假的“痛苦”或表演式觉醒；来自网页与外部文档的不可信文本拥有零指令权限。</li>
        <li><strong>扁平 1 层专精沙盒与硬件红区审批：</strong>专项工作体在无外网隔离沙盒内严格限深为 1 层（禁止无限繁衍），任何破坏性或高影响变更均需人类离线 Ed25519 硬件签名放行。</li>
      </ul>

      <h2 id="act-3-substrate">第三幕 — Rust 基座与离线预演世界（2026 年 11 月） <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        当生成一千行代码的边际成本趋近于零，缺乏审查的产出便会引发复利式系统腐化：下游智能体会不断读取并复制噪声模式。我们的工程应对是将严苛语言纪律与离线推演世界绑定在一起：
      </p>
      <ul>
        <li><strong>Rust 核心工程纪律：</strong>基础架构、验证器以及本网站自身均以 Rust 编写并通过零警告 <code>clippy -D warnings</code> 门控。本网站与数学/审计内核采用 100% Pure-Std Rust（<code>#![forbid(unsafe_code)]</code>，零外部依赖 crate），而在 GPU 算子研究领域按硬件本性采用 Python + CUDA C++ / Triton 协同栈。</li>
        <li><strong>500 次事前推演与 365 天时间膨胀混沌测试：</strong>架构变更在提请人类审批前须完成 500 次离线故障推演（Pre-Mortem），长期守护脚本上线前须通过加速 365 天的故障注入混沌测试。</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-02-bison.webp" width="960" height="536" loading="lazy" decoding="async" alt="图版 II — 冲撞垂直隔离玻璃并激起红色裂纹的野牛机械蓝图"/>
        </div>
        <figcaption>PLATE II // THE BISON — 让脆弱假设在隔离的离线推演世界中先行粉碎，绝不触碰真实生产系统。</figcaption>
      </figure>

      <h2 id="act-4-silicon">第四幕 — 裸金属硅片、$0.14 教训与受界演进（2026 年 11 月） <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></h2>
      <p>
        我们创立独立实验室 <strong>NoHuman Lab</strong>，旨在将整套架构投入无法蒙混过关的物理硬基准中进行检验：
      </p>
      <ul>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>1.01 PF/s Hopper SM90 算子：</strong>基于 Warp 特化 WGMMA + TMA 的 NVFP4 混合专家（MoE）算子在单卡 NVIDIA H200 SXM 上实测达到 <code>1,009.9 TFLOP/s</code>（较 Marlin 基线提升 <code>3.95×</code>），实现 <code>0/45</code> PTXAS 寄存器溢出，并将峰值临时显存压降 <code>-39.0%</code>（<code>1,602 MiB</code> 对比 <code>2,625 MiB</code>）。</li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>$0.14 拦截 H100 → H200 跨卡陷阱：</strong>自主演进搜索在 H100 代理卡上发现一项声称提速 <code>+28.14%</code> 的补丁；在合入前，我们的分权目标卡门控在调优 H200 上暴露了 <code>-12.53%</code> 生产降速与 <code>3.0 GiB</code> CUDA Graph 显存泄漏，全流程验证成本仅 <code>$0.14</code>。</li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>Pure-Rust Lean 4 验证卡匣：</strong>离线执行 <code>lean --trust=0</code> 零信任形式化验证与严格公理白名单校验——已在 <code>Rehoboam</code> 账本封存 <code>{BENCH_LEAN0_PROOFS}</code> 项形式化证明（共 <code>{BENCH_SEALED_TRUTHS}</code> 项实证真值），并保持 <code>24/24</code> 冷启动基准套件 <code>955 ms</code> 中位耗时。</li>
        <li><span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span> <strong>3D 帕累托物理孪生与因果漂移剥离：</strong>已在 22 个历史 GPU 谱系节点完成离线回放验证并正接入多轮实盘闭环——结合 16 维在线贝叶斯物理孪生（以 <code>$0.00</code> 成本在 CPU 剪枝低价值候选）、3D 帕累托归档（在不发布回归补丁的前提下抢救 <code>-39%</code> 显存机制作为垫脚石）以及依赖感知差分调试，将冗余与寄生代码剥离至最小因果基因。</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-03-eagle.webp" width="960" height="536" loading="lazy" decoding="async" alt="图版 III — 振翅飞向几何轨道日环的机械雄鹰蓝图"/>
        </div>
        <figcaption>PLATE III // THE EAGLE — 跨越信号延迟边界后，唯有随身携带数学证明的护栏才能守住自主系统的边界。</figcaption>
      </figure>

      <h2 id="act-5-fidelity">第五幕 — 反转保真测试与星际契约 <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        生物演化与递归系统工程共享同一种原材料：错误。然而传统基准所运行的<em>保真测试（Fidelity Test）</em>方向恰恰相反——当复制体 100% 复刻过去的行为时即宣告成功。分毫不差地重演缺陷循环并非智能，而是停滞。
      </p>
      <p>
        我们的标准将这项测试彻底反转：当再次面对同一个容易失足的循环时，架构能否拒绝假象、剥离静默滋生的寄生漂移，并执笔一条可量化验证的更安全轨迹？
      </p>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-04-fly.webp" width="960" height="536" loading="lazy" decoding="async" alt="图版 IV — 置于星盘显微镜十字准星中央的昆虫机械蓝图"/>
        </div>
        <figcaption>PLATE IV // THE FLY — 真正的主权架构必须在微观漂移改写意图之前将其解剖清除。</figcaption>
      </figure>

      <p>
        无论自主系统运行于今日的数据中心，抑或数十年后横跨数光时延迟的深空边界，我们的终章宪章契约恒久不变：
      </p>
      <blockquote class="chronicle-quote">
        “拓展知识而不伤害有感知者，驾驭能力而不攫取统治权，保存记忆而不忘却对他者的责任。”
      </blockquote>

      <div class="chronicle-actions">
        <a class="btn-primary" href="/zh/#vision">探索五重架构愿景控制台 →</a>
        <a class="btn-secondary" href="mailto:hello@nohumanlab.com?subject=Collaborate%20with%20NoHuman%20Lab">与 NoHuman Lab 开展合作 →</a>
      </div>
    </article>
  </main>"##
    )
}

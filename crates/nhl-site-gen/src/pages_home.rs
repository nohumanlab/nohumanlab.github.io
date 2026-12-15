// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Shared home page components and EN/TH dispatcher (`pages_home_en` & `pages_home_th`).

use crate::markdown::{html_escaped_len, push_html_escaped};
use crate::pages_home_en::build_home_en_main;
use crate::pages_home_th::build_home_th_main;
use crate::pages_home_zh::build_home_zh_main;
use crate::ssot::{
    html_text_with_nbsp, BifLabels, SiteLang, BENCH_LEAN0_PROOFS, BENCH_PPL_GATE_PCT,
    BENCH_SEALED_TRUTHS, BENCH_VRAM_CUT_PCT, COLLAB_BOUNDARY_EN, COLLAB_BOUNDARY_TH,
    COLLAB_BOUNDARY_ZH, COLLAB_TRACKS, CONTACT_EMAIL, COPOC_PROTOCOL_KICKER, COPOC_STEPS,
    copoc_protocol_title, LAB_LOCATION_EN, LAB_LOCATION_TH, LAB_LOCATION_ZH, RSI_GEN0_PERF,
    RSI_GEN1_GATE, RSI_GEN2_PERF, RSI_GEN3_PERF, RSI_GEN4_PERF, SECURITY_EMAIL,
};

pub(crate) const INVERSION_TWIN_HTML: &str = r##"<div class="inversion-twin-grid" role="group" aria-label="H100 lab illusion vs H200 production telemetry comparison">
          <div class="inv-card">
            <div class="inv-card-title">EXECUTION TIME (µs · FASTER ↓)</div>
            <div class="inv-row">
              <div class="inv-row-head"><span>Lab Chip Baseline (H100)</span><span class="inv-val">4,045.6 µs</span></div>
              <div class="inv-track"><div class="inv-bar inv-w-100"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head is-strong"><span>AI Lab Claim (+28.1%)</span><span class="inv-val">2,907.1 µs</span></div>
              <div class="inv-track"><div class="inv-bar is-sec inv-w-72"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head is-strong"><span>Prod Baseline (Tuned H200)</span><span class="inv-val">2,302.3 µs</span></div>
              <div class="inv-track"><div class="inv-bar is-fg inv-w-57"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head is-danger"><span>AI Patch in Prod (BLOCKED)</span><span class="inv-val">2,590.8 µs (-12.5%)</span></div>
              <div class="inv-track"><div class="inv-bar is-danger inv-w-64"></div></div>
            </div>
          </div>
          <div class="inv-card">
            <div class="inv-card-title">PEAK MEMORY (MiB · LEANER ↓)</div>
            <div class="inv-row">
              <div class="inv-row-head is-danger"><span>Unchecked AI Patch (Leak)</span><span class="inv-val">3,072.0 MiB</span></div>
              <div class="inv-track"><div class="inv-bar is-danger inv-w-100"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head"><span>Standard Baseline (Triton)</span><span class="inv-val">2,624.5 MiB</span></div>
              <div class="inv-track"><div class="inv-bar inv-w-85"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head is-strong"><span>Target Safety Budget</span><span class="inv-val">2,048.0 MiB</span></div>
              <div class="inv-track"><div class="inv-bar is-sec inv-w-67"></div></div>
            </div>
            <div class="inv-row">
              <div class="inv-row-head is-strong"><span>Our Enforced Gate (-39.0%)</span><span class="inv-val">1,602.1 MiB</span></div>
              <div class="inv-track"><div class="inv-bar is-fg inv-w-52"></div></div>
            </div>
          </div>
        </div>"##;

pub(crate) fn build_audit_receipt(lang: &str) -> &'static str {
    match SiteLang::from_tag(lang) {
        SiteLang::En => r##"<div class="audit-receipt" role="region" aria-label="Clean-room hardware and formal proof receipt">
          <div class="audit-receipt-head">
            <span class="audit-receipt-kicker">CLEAN-ROOM VERIFIER · NODE #13-REV1</span>
            <span class="ep-tag is-covenant">BLOCKED · $0.14 GATE</span>
          </div>
          <div class="audit-receipt-body">
            <div class="audit-cmd">&gt; cuobjdump --dump-resource-usage | cleanroom-gate --target=sm90_h200</div>
            <div class="audit-row"><span class="audit-key">h100_lab</span><span class="audit-val">regs=75 · smem=24,576 B → 2,907.11 µs (+28.14% LAB)</span></div>
            <div class="audit-row is-danger"><span class="audit-key">h200_prod</span><span class="audit-val">regs=128 · smem=81,920 B → 2,590.80 µs (-12.53% REJECTED)</span></div>
            <div class="audit-row is-strong"><span class="audit-key">invariants</span><span class="audit-val">vram_m8192=1,602.1 MiB (-39.0%) · max_err=0.0 · lean(--trust=0)=24/24</span></div>
          </div>
        </div>"##,
        SiteLang::Th => r##"<div class="audit-receipt" role="region" aria-label="บันทึกหลักฐานด่านตรวจฮาร์ดแวร์และสมการจริง">
          <div class="audit-receipt-head">
            <span class="audit-receipt-kicker">CLEAN-ROOM VERIFIER · NODE #13-REV1</span>
            <span class="ep-tag is-covenant">ระงับขึ้นงานจริง · $0.14</span>
          </div>
          <div class="audit-receipt-body">
            <div class="audit-cmd">&gt; cuobjdump --dump-resource-usage | cleanroom-gate --target=sm90_h200</div>
            <div class="audit-row"><span class="audit-key">h100_lab</span><span class="audit-val">regs=75 · smem=24,576 B → 2,907.11 µs (+28.14% LAB)</span></div>
            <div class="audit-row is-danger"><span class="audit-key">h200_prod</span><span class="audit-val">regs=128 · smem=81,920 B → 2,590.80 µs (-12.53% REJECTED)</span></div>
            <div class="audit-row is-strong"><span class="audit-key">invariants</span><span class="audit-val">vram_m8192=1,602.1 MiB (-39.0%) · max_err=0.0 · lean(--trust=0)=24/24</span></div>
          </div>
        </div>"##,
        SiteLang::Zh => r##"<div class="audit-receipt" role="region" aria-label="洁净室硬件实测与形式化验证回执">
          <div class="audit-receipt-head">
            <span class="audit-receipt-kicker">CLEAN-ROOM VERIFIER · NODE #13-REV1</span>
            <span class="ep-tag is-covenant">已拦截 · $0.14 门控</span>
          </div>
          <div class="audit-receipt-body">
            <div class="audit-cmd">&gt; cuobjdump --dump-resource-usage | cleanroom-gate --target=sm90_h200</div>
            <div class="audit-row"><span class="audit-key">h100_lab</span><span class="audit-val">regs=75 · smem=24,576 B → 2,907.11 µs (+28.14% LAB)</span></div>
            <div class="audit-row is-danger"><span class="audit-key">h200_prod</span><span class="audit-val">regs=128 · smem=81,920 B → 2,590.80 µs (-12.53% REJECTED)</span></div>
            <div class="audit-row is-strong"><span class="audit-key">invariants</span><span class="audit-val">vram_m8192=1,602.1 MiB (-39.0%) · max_err=0.0 · lean(--trust=0)=24/24</span></div>
          </div>
        </div>"##,
    }
}

pub(crate) fn build_bif_hud_html(bif: &BifLabels) -> String {
    let left = html_text_with_nbsp(bif.left);
    let gate = html_text_with_nbsp(bif.gate_lock);
    let right = html_text_with_nbsp(bif.right_lock);
    format!(
        r##"      <div class="bif-hud-grid reveal-d1" data-reveal>
        <div class="bif-hud-item">
          <div class="bif-hud-kicker">01 · INPUT SIGNAL</div>
          <div id="bif-left-status" class="bif-hud-val">{left}</div>
        </div>
        <div class="bif-hud-item">
          <div class="bif-hud-kicker">02 · INDEPENDENT GATE</div>
          <div id="bif-gate-status" class="bif-hud-val" aria-live="off">{gate}</div>
        </div>
        <div class="bif-hud-item">
          <div class="bif-hud-kicker">03 · LIVE PRODUCTION</div>
          <div id="bif-right-status" class="bif-hud-val" aria-live="off">{right}</div>
        </div>
      </div>"##
    )
}

pub(crate) fn build_rsi_trajectory_table(lang: &str) -> String {
    let ppl_gate = html_text_with_nbsp(BENCH_PPL_GATE_PCT);
    match SiteLang::from_tag(lang) {
        SiteLang::En => format!(
            r##"      <table class="okc-table reveal-d2" data-reveal aria-label="Verified multi-generation Bounded RSI trajectory on Hopper H200 SXM">
        <thead>
          <tr>
            <th>Gen</th>
            <th>Evolution Step</th>
            <th>Bare-Silicon Outcome</th>
            <th>Split-Trust Verifier &amp; Pareto Action</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">Gen 0</td>
            <td class="okc-name">Marlin W4A16 Baseline</td>
            <td class="okc-impact">{RSI_GEN0_PERF}</td>
            <td class="okc-proof">2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 1</td>
            <td class="okc-name">H100 Proxy Candidate <span class="ep-tag is-covenant">BLOCKED</span></td>
            <td class="okc-impact">{RSI_GEN1_GATE}</td>
            <td class="okc-proof">Pareto Rescued: {BENCH_VRAM_CUT_PCT} Scratch VRAM (1,602.1 MiB)</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 2</td>
            <td class="okc-name">SM90 W4A16 Grouped MoE <span class="ep-tag is-verified">VERIFIED</span></td>
            <td class="okc-impact">{RSI_GEN2_PERF}</td>
            <td class="okc-proof">+0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 3</td>
            <td class="okc-name">SM90 Per-Token W4A8 <span class="ep-tag is-rnd">PPL FLAGGED</span></td>
            <td class="okc-impact">{RSI_GEN3_PERF}</td>
            <td class="okc-proof">0/45 Spills · Gate Flagged +1.481% Sink PPL Drift</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 4</td>
            <td class="okc-name">SM90 Sub-Row Blockwise W4A8 <span class="ep-tag is-verified">BOUNDED PARETO</span></td>
            <td class="okc-impact">{RSI_GEN4_PERF}</td>
            <td class="okc-proof">{ppl_gate} Accuracy Gate Passed · 0/45 Spills · 3.94× GSM8K</td>
          </tr>
        </tbody>
      </table>"##
        ),
        SiteLang::Th => format!(
            r##"      <table class="okc-table reveal-d2" data-reveal aria-label="เส้นทางวิวัฒนาการ Bounded RSI ข้าม 5 รุ่นบน Hopper H200 SXM">
        <thead>
          <tr>
            <th>รุ่น</th>
            <th>ขั้นวิวัฒนาการ</th>
            <th>ผลวัดบนซิลิคอนจริง</th>
            <th>คำตัดสินด่านตรวจและการกู้ Pareto</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">Gen 0</td>
            <td class="okc-name">Marlin W4A16 Baseline</td>
            <td class="okc-impact">{RSI_GEN0_PERF}</td>
            <td class="okc-proof">2,624.5 MiB Scratch · 0.000% Qwen3 PPL Δ</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 1</td>
            <td class="okc-name">แพตช์ลวงจาก H100 <span class="ep-tag is-covenant">สกัดทิ้ง</span></td>
            <td class="okc-impact">{RSI_GEN1_GATE}</td>
            <td class="okc-proof">กู้กิ่ง Pareto: ลด Scratch VRAM {BENCH_VRAM_CUT_PCT} (1,602.1 MiB)</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 2</td>
            <td class="okc-name">SM90 W4A16 Grouped MoE <span class="ep-tag is-verified">ผ่านด่าน</span></td>
            <td class="okc-impact">{RSI_GEN2_PERF}</td>
            <td class="okc-proof">+0.030% Qwen3 PPL Δ · 0/45 PTXAS Spills</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 3</td>
            <td class="okc-name">SM90 Per-Token W4A8 <span class="ep-tag is-rnd">ติดธง PPL</span></td>
            <td class="okc-impact">{RSI_GEN3_PERF}</td>
            <td class="okc-proof">0/45 Spills · ด่านจับอาการ PPL เบี่ยง +1.481% ส่งต่อรุ่น 4</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 4</td>
            <td class="okc-name">SM90 Sub-Row Blockwise W4A8 <span class="ep-tag is-verified">BOUNDED PARETO</span></td>
            <td class="okc-impact">{RSI_GEN4_PERF}</td>
            <td class="okc-proof">ผ่านเกณฑ์ความแม่นยำ {ppl_gate} · 0/45 Spills · GSM8K เร็วขึ้น 3.94×</td>
          </tr>
        </tbody>
      </table>"##
        ),
        SiteLang::Zh => format!(
            r##"      <table class="okc-table reveal-d2" data-reveal aria-label="Hopper H200 SXM 上经验证的多代受界递归自我改进演进轨迹">
        <thead>
          <tr>
            <th>代次</th>
            <th>演进阶段</th>
            <th>裸金属硅片实测结果</th>
            <th>分权验证器裁决与帕累托保留</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">Gen 0</td>
            <td class="okc-name">Marlin W4A16 基线</td>
            <td class="okc-impact">{RSI_GEN0_PERF}</td>
            <td class="okc-proof">2,624.5 MiB 临时显存 · 0.000% Qwen3 PPL Δ</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 1</td>
            <td class="okc-name">H100 代理候选补丁 <span class="ep-tag is-covenant">已拦截</span></td>
            <td class="okc-impact">{RSI_GEN1_GATE}</td>
            <td class="okc-proof">帕累托垫脚石保留：临时显存降低 {BENCH_VRAM_CUT_PCT}（1,602.1 MiB）</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 2</td>
            <td class="okc-name">SM90 W4A16 Grouped MoE <span class="ep-tag is-verified">已验证</span></td>
            <td class="okc-impact">{RSI_GEN2_PERF}</td>
            <td class="okc-proof">+0.030% Qwen3 PPL Δ · 0/45 PTXAS 寄存器溢出</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 3</td>
            <td class="okc-name">SM90 Per-Token W4A8 <span class="ep-tag is-rnd">PPL 预警</span></td>
            <td class="okc-impact">{RSI_GEN3_PERF}</td>
            <td class="okc-proof">0/45 溢出 · 门控捕获 +1.481% 激活沉降 PPL 漂移</td>
          </tr>
          <tr>
            <td class="okc-idx">Gen 4</td>
            <td class="okc-name">SM90 Sub-Row Blockwise W4A8 <span class="ep-tag is-verified">BOUNDED PARETO</span></td>
            <td class="okc-impact">{RSI_GEN4_PERF}</td>
            <td class="okc-proof">通过 {ppl_gate} 跨语料精度门控 · 0/45 溢出 · GSM8K 加速 3.94×</td>
          </tr>
        </tbody>
      </table>"##
        ),
    }
}

pub(crate) fn build_99pct_thesis_section(lang: &str) -> String {
    match SiteLang::from_tag(lang) {
        SiteLang::Th => format!(
            r##"    <section id="roadmap-99" class="open-section" aria-labelledby="roadmap-99-heading">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">06 · Beyond Today’s 1% — The 99% Architecture</div>
          <h2 id="roadmap-99-heading" class="section-title">5 แกนสถาปัตยกรรม 99% เหนือตัวเลขเคอร์เนลเดี่ยว</h2>
          <p class="section-sub">เคอร์เนล Prefill ระดับ 1.01 PF/s (M=8192), การลดแรมชั่วคราว -39.0%, บทพิสูจน์ Lean 4 (--trust=0) {BENCH_LEAN0_PROOFS} บท และด่านสกัด $0.14 เป็นเพียงบัตรผ่าน 1% แรกเพื่อตัดการหลอกตัวเอง — พื้นที่อีก 99% ที่ตัดสินผลลัพธ์ระยะยาวอยู่ที่การทบต้นทั้ง 5 แกนระดับระบบด้านล่าง</p>
        </div>
      </div>
      <table class="okc-table reveal-d1" data-reveal aria-label="สถาปัตยกรรม 99% ทั้ง 5 แกนของ NoHuman Lab">
        <thead>
          <tr>
            <th>แกน</th>
            <th>พื้นที่สถาปัตยกรรมและสถานะ</th>
            <th>คอขวดของระบบยุค 1%</th>
            <th>กลไกทบต้นของ NoHuman Lab</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01 · 25%</td>
            <td class="okc-name">Algorithm–Silicon–Proof Co-Synthesis <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">จูนสมการ Transformer เดิมจนชนเพดานเหล็ก และเขียนโค้ดใหม่ซ้ำทั้งไฟล์ 60–85%</td>
            <td class="okc-proof">คอมไพล์สูตรลดรูปที่พิสูจน์ขอบเขตคลาดเคลื่อนด้วย Lean 4 (--trust=0) ลงซิลิคอนไร้ Python คู่กับ AST Subtree Annealing แช่แข็งบล็อกที่ผ่านด้วย SHA-256</td>
          </tr>
          <tr>
            <td class="okc-idx">02 · 25%</td>
            <td class="okc-name">Tri-Axis Closed-Loop RSI (Intelligence × Memory × Identity) <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">เร่งแต่ความฉลาดจนความจำล้นตีกัน แพร่เชื้อผิดพลาดข้ามเอเจนต์ และตัวตนเพี้ยนข้ามรุ่น</td>
            <td class="okc-proof">ดึงความจำตามผลต่างจริง (Counterfactual Salience), ย่อยความพลาดยามหลับเป็นด่าน Rust ที่รันได้จริง และล็อกตัวตนใน Orthogonal Null-Space</td>
          </tr>
          <tr>
            <td class="okc-idx">03 · 20%</td>
            <td class="okc-name">End-to-End System Physics &amp; Verifier-Gated Stigmergy <span class="ep-tag is-verified">SHADOW SOAK</span> <span class="ep-tag is-rnd">LAB R&amp;D</span></td>
            <td class="okc-impact">ชนะใน Microbenchmark แต่แพ้จริงเพราะ Python overhead, PCIe spill และแชตยาวระหว่างเอเจนต์</td>
            <td class="okc-proof">คุมงบความหน่วงแบบ Integer RSS ทั้งท่อ บีบตารางฝังต่ำกว่า 4-bit แบบ Zero-PCIe สำหรับ single-stream (cc=1) และประสานงานด้วยร่องรอยที่ผ่านด่านตรวจจริงเท่านั้น</td>
          </tr>
          <tr>
            <td class="okc-idx">04 · 15%</td>
            <td class="okc-name">Specification Grounding &amp; Active Reality Probing <span class="ep-tag is-verified">VERIFIED TODAY</span></td>
            <td class="okc-impact">บทพิสูจน์คณิตศาสตร์ยืนยันเพียง A ⇒ B แต่ไม่รับประกันว่าฮาร์ดแวร์จริงตรงตามสมมติฐาน A</td>
            <td class="okc-proof">ยิงโพรบซิลิคอนเชิงรุก ($0.14 VoI), จำลอง Pre-Mortem 500 รอบ, บทพิสูจน์ Lean 4 (--trust=0) {BENCH_LEAN0_PROOFS} บท ({BENCH_SEALED_TRUTHS} รายการซีล) และ Martingale Drift Servo</td>
          </tr>
          <tr>
            <td class="okc-idx">05 · 15%</td>
            <td class="okc-name">Expand-to-Compress &amp; 1 · 6 · 1 Sovereignty <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">COVENANT</span></td>
            <td class="okc-impact">ขยายคลัสเตอร์จนต้นทุนบานปลายและมนุษย์ตรวจสอบย้อนหลังไม่ได้จริง</td>
            <td class="okc-proof">ใช้ Cloud GPU เป็นนั่งร้านชั่วคราวแล้วกลั่นลง Pure-Std Rust และซิลิคอนอธิปไตย ภายใต้เกราะขนส่ง Post-Quantum และลายเซ็นออฟไลน์ Ed25519</td>
          </tr>
        </tbody>
      </table>
    </section>"##
        ),
        SiteLang::Zh => format!(
            r##"    <section id="roadmap-99" class="open-section" aria-labelledby="roadmap-99-heading">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">06 · Beyond Today’s 1% — The 99% Architecture</div>
          <h2 id="roadmap-99-heading" class="section-title">超越单点基准的 99% 五维复利架构</h2>
          <p class="section-sub">1.01 PF/s 预填充算子（M=8192）、-39.0% 临时显存、{BENCH_LEAN0_PROOFS} 项 Lean 4 (--trust=0) 证明与 $0.14 门控只是防止自欺的 1% 入场券——决定长期护城河的 99% 在于以下五维系统闭环。</p>
        </div>
      </div>
      <table class="okc-table reveal-d1" data-reveal aria-label="NoHuman Lab 99% 五维系统架构">
        <thead>
          <tr>
            <th>维度</th>
            <th>架构支柱与实证状态</th>
            <th>1% 时代的结构性瓶颈</th>
            <th>NoHuman Lab 复利演进机制</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01 · 25%</td>
            <td class="okc-name">Algorithm–Silicon–Proof Co-Synthesis <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">在既有 Transformer 方程上逼近硅片极限，且局部报错触发 60–85% 全文件重写</td>
            <td class="okc-proof">将经 Lean 4 (--trust=0) 证明误差上界的化简算子直接编译为零 Python GPU 二进制，并结合 SHA-256 冻结跨度的 AST 局部子树退火</td>
          </tr>
          <tr>
            <td class="okc-idx">02 · 25%</td>
            <td class="okc-name">Tri-Axis Closed-Loop RSI（智能 × 记忆 × 身份） <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">单轴加速智能导致记忆堆积冲突、跨智能体错误传染与多代微调身份漂移</td>
            <td class="okc-proof">基于反事实显著性的结果加权召回、离线休眠将失败蒸馏为可执行 Rust 门控，并以正交零空间护盾锁定多代身份不变性</td>
          </tr>
          <tr>
            <td class="okc-idx">03 · 20%</td>
            <td class="okc-name">End-to-End System Physics &amp; Verifier-Gated Stigmergy <span class="ep-tag is-verified">SHADOW SOAK</span> <span class="ep-tag is-rnd">LAB R&amp;D</span></td>
            <td class="okc-impact">微基准领先却被 Python 调度、PCIe 搬运与高噪声自然语言群聊吞噬</td>
            <td class="okc-proof">全链路整数 RSS 延迟/误差预算、面向单流解码（cc=1）的零 PCIe 亚 4-bit 压缩与混合投机解码，以及仅由验证回执驱动的去聊天化协作场</td>
          </tr>
          <tr>
            <td class="okc-idx">04 · 15%</td>
            <td class="okc-name">Specification Grounding &amp; Active Reality Probing <span class="ep-tag is-verified">VERIFIED TODAY</span></td>
            <td class="okc-impact">形式化验证仅证明 A ⇒ B，无法保证物理硬件与现实世界满足前提 A</td>
            <td class="okc-proof">主动价值信息（$0.14 VoI）硬件证伪探针、500 次沙盒割集事前推演、{BENCH_LEAN0_PROOFS} 项 Lean 4 (--trust=0) 证明（{BENCH_SEALED_TRUTHS} 项封存）与鞅漂移伺服</td>
          </tr>
          <tr>
            <td class="okc-idx">05 · 15%</td>
            <td class="okc-name">Expand-to-Compress &amp; 1 · 6 · 1 Sovereignty <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">COVENANT</span></td>
            <td class="okc-impact">无限堆叠集群推高单位推理成本，并削弱人类可审计的主权边界</td>
            <td class="okc-proof">仅将云端 GPU 作为临时探索脚手架，将验证成果蒸馏回 Pure-Std Rust 与本地主权硬件，并配以后量子传输护盾与离线 Ed25519 人工签批</td>
          </tr>
        </tbody>
      </table>
    </section>"##
        ),
        SiteLang::En => format!(
            r##"    <section id="roadmap-99" class="open-section" aria-labelledby="roadmap-99-heading">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">06 · Beyond Today’s 1% — The 99% Architecture</div>
          <h2 id="roadmap-99-heading" class="section-title">Five Compounding Pillars Beyond Point-Benchmarks</h2>
          <p class="section-sub">A 1.01 PF/s prefill kernel (M=8192), -39.0% scratch VRAM, {BENCH_LEAN0_PROOFS} Lean 4 (--trust=0) proofs, and a $0.14 gate are table stakes — the 1% admission ticket against self-deception. The remaining 99% compounds across five system-level pillars.</p>
        </div>
      </div>
      <table class="okc-table reveal-d1" data-reveal aria-label="Five compounding pillars of the 99% architecture">
        <thead>
          <tr>
            <th>Pillar</th>
            <th>Architectural Frontier &amp; Tier</th>
            <th>1% Era Bottleneck</th>
            <th>NoHuman Lab Compounding Mechanism</th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01 · 25%</td>
            <td class="okc-name">Algorithm–Silicon–Proof Co-Synthesis <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">Tuning fixed dense Transformer equations hits silicon roofline; full-file rewrites waste 60–85% of tokens</td>
            <td class="okc-proof">Compile Lean 4 (--trust=0) error-bounded operator reductions directly into zero-Python GPU binaries alongside SHA-256 frozen-span AST subtree annealing</td>
          </tr>
          <tr>
            <td class="okc-idx">02 · 25%</td>
            <td class="okc-name">Tri-Axis Closed-Loop RSI (Intelligence × Memory × Identity) <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></td>
            <td class="okc-impact">Single-axis intelligence scaling drives append-only memory interference, multi-agent contagion, and silent persona drift</td>
            <td class="okc-proof">Outcome-weighted counterfactual recall, sleep-time distillation of failures into executable Rust gates, and orthogonal null-space shields locking identity invariants</td>
          </tr>
          <tr>
            <td class="okc-idx">03 · 20%</td>
            <td class="okc-name">End-to-End System Physics &amp; Verifier-Gated Stigmergy <span class="ep-tag is-verified">SHADOW SOAK</span> <span class="ep-tag is-rnd">LAB R&amp;D</span></td>
            <td class="okc-impact">Microbenchmark wins vanish under Python dispatch overhead, PCIe stalls, and high-noise conversational agent chat</td>
            <td class="okc-proof">Integer Root-Sum-Square (RSS) end-to-end latency/error budgets, Zero-PCIe sub-4-bit table compression for single-stream (cc=1) decode, and receipt-gated stigmergic fields</td>
          </tr>
          <tr>
            <td class="okc-idx">04 · 15%</td>
            <td class="okc-name">Specification Grounding &amp; Active Reality Probing <span class="ep-tag is-verified">VERIFIED TODAY</span></td>
            <td class="okc-impact">Formal verification proves A ⇒ B, yet never guarantees physical silicon satisfies premise A</td>
            <td class="okc-proof">Active $0.14 Value-of-Information (VoI) silicon probes, 500-trial sandbox cutset pre-mortems, {BENCH_LEAN0_PROOFS} Lean 4 (--trust=0) proofs ({BENCH_SEALED_TRUTHS} sealed), and martingale drift servos</td>
          </tr>
          <tr>
            <td class="okc-idx">05 · 15%</td>
            <td class="okc-name">Expand-to-Compress &amp; 1 · 6 · 1 Sovereignty <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">COVENANT</span></td>
            <td class="okc-impact">Unbounded cluster expansion drives rising marginal compute cost and erodes human auditability</td>
            <td class="okc-proof">Use burst cloud GPUs strictly as temporary scaffolding to distill durable capability into Pure-Std Rust and local silicon under post-quantum shields and offline Ed25519 sign-off</td>
          </tr>
        </tbody>
      </table>
    </section>"##
        ),
    }
}

const COLLAB_CARD_OPEN: &str = "        <article class=\"collab-card";
const COLLAB_CARD_TAG: &str = "\" data-reveal>\n          <span class=\"collab-tag\">";
const COLLAB_CARD_H3: &str = "</span>\n          <h3>";
const COLLAB_CARD_P: &str = "</h3>\n          <p>";
const COLLAB_CARD_CLOSE: &str = "</p>\n        </article>\n";

const COPOC_STEP_OPEN: &str =
    "          <li class=\"collab-copoc-step\">\n            <span class=\"collab-tag\">";
const COPOC_STEP_H4: &str = "</span>\n            <h4>";
const COPOC_STEP_P: &str = "</h4>\n            <p>";
const COPOC_STEP_CLOSE: &str = "</p>\n          </li>\n";

const COLLAB_SEC_OPEN: &str =
    "    <section id=\"collaborate\" class=\"open-section\" aria-labelledby=\"collab-heading\">\n      <div class=\"section-head\" data-reveal>\n        <div>\n          <div class=\"section-kicker\">";
const COLLAB_SEC_H2: &str = "</div>\n          <h2 id=\"collab-heading\" class=\"section-title\">";
const COLLAB_SEC_SUB: &str = "</h2>\n          <p class=\"section-sub\">";
const COLLAB_SEC_PILL: &str = "</p>\n        </div>\n        <a class=\"pill-btn\" href=\"mailto:";
const COLLAB_MAIL_QUERY: &str = "?subject=Research%20Collaboration%20%E2%80%94%20NoHuman%20Lab\">";
const COLLAB_GRID_OPEN: &str = "</a>\n      </div>\n      <div class=\"collab-grid\">\n";
const COLLAB_COPOC_OPEN: &str =
    "      </div>\n      <div class=\"collab-copoc reveal-d1\" data-reveal>\n        <div class=\"collab-copoc-head\">\n          <span class=\"audit-receipt-kicker\">";
const COLLAB_COPOC_H3: &str = "</span>\n          <h3>";
const COLLAB_COPOC_GRID_OPEN: &str = "</h3>\n        </div>\n        <ol class=\"collab-copoc-grid\">\n";
const COLLAB_BOUNDARY_OPEN: &str =
    "        </ol>\n      </div>\n      <div class=\"collab-boundary reveal-d2\" data-reveal>\n        <div class=\"collab-boundary-copy\">\n          <span class=\"audit-receipt-kicker\">";
const COLLAB_BOUNDARY_LOC_SEP: &str = " · ";
const COLLAB_BOUNDARY_P: &str = "</span>\n          <p>";
const COLLAB_ACTIONS_PRI: &str = "</p>\n        </div>\n        <div class=\"collab-boundary-actions\">\n          <a class=\"btn-primary\" href=\"mailto:";
const COLLAB_ACTIONS_SEC: &str = "</a>\n          <a class=\"btn-secondary\" href=\"mailto:";
const COLLAB_SEC_QUERY: &str = "?subject=Security%20Disclosure%20%E2%80%94%20NoHuman%20Lab\">";
const COLLAB_SEC_CLOSE: &str = "</a>\n        </div>\n      </div>\n    </section>";

fn reveal_delay_class(idx: usize) -> &'static str {
    match idx {
        1 => " reveal-d1",
        2 => " reveal-d2",
        3 => " reveal-d3",
        _ => "",
    }
}

fn collab_card_byte_len(tag: &str, title: &str, body: &str, rev_cls: &str) -> usize {
    COLLAB_CARD_OPEN.len()
        + rev_cls.len()
        + COLLAB_CARD_TAG.len()
        + html_escaped_len(tag)
        + COLLAB_CARD_H3.len()
        + html_escaped_len(title)
        + COLLAB_CARD_P.len()
        + html_escaped_len(body)
        + COLLAB_CARD_CLOSE.len()
}

fn copoc_step_byte_len(tag: &str, phase: &str, body: &str) -> usize {
    COPOC_STEP_OPEN.len()
        + html_escaped_len(tag)
        + COPOC_STEP_H4.len()
        + html_escaped_len(phase)
        + COPOC_STEP_P.len()
        + html_escaped_len(body)
        + COPOC_STEP_CLOSE.len()
}

fn append_escaped_collab_card(
    out: &mut String,
    tag: &str,
    title: &str,
    body: &str,
    rev_cls: &str,
) {
    out.push_str(COLLAB_CARD_OPEN);
    out.push_str(rev_cls);
    out.push_str(COLLAB_CARD_TAG);
    push_html_escaped(out, tag);
    out.push_str(COLLAB_CARD_H3);
    push_html_escaped(out, title);
    out.push_str(COLLAB_CARD_P);
    push_html_escaped(out, body);
    out.push_str(COLLAB_CARD_CLOSE);
}

fn append_escaped_copoc_step(out: &mut String, tag: &str, phase: &str, body: &str) {
    out.push_str(COPOC_STEP_OPEN);
    push_html_escaped(out, tag);
    out.push_str(COPOC_STEP_H4);
    push_html_escaped(out, phase);
    out.push_str(COPOC_STEP_P);
    push_html_escaped(out, body);
    out.push_str(COPOC_STEP_CLOSE);
}

pub(crate) fn build_collab_scope_section(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let (kicker, title, sub, boundary_kicker, boundary_txt, mail_cta, sec_cta, location) =
        match site_lang {
            SiteLang::Th => (
                "08 · Collaboration Scope",
                "ขอบเขตความร่วมมือวิจัย ฮาร์ดแวร์ และ Scoped Co-PoC",
                "เปิดรับความร่วมมือทางวิศวกรรมและ Scoped Co-PoC ที่วัดผลบนซิลิคอนจริง, บทพิสูจน์ Lean 4 (--trust=0) และสุขอนามัยโมเดล Pure-Rust ภายใต้มาตรฐาน Zero False-Green",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_TH,
                "ส่งข้อเสนอวิจัย / Scoped Co-PoC →",
                "แจ้งช่องโหว่ (RFC 9116) →",
                LAB_LOCATION_TH,
            ),
            SiteLang::Zh => (
                "08 · Collaboration Scope",
                "科研合作、算力共建与联合 PoC 范围",
                "面向注重裸金属硅片实测、Lean 4 (--trust=0) 形式化证明、Pure-Rust 模型安全门控与洁净室可复现 PoC 实证的研发机构及工程团队开放合作。",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_ZH,
                "发起科研或联合 PoC 交流 →",
                "安全漏洞披露（RFC 9116） →",
                LAB_LOCATION_ZH,
            ),
            SiteLang::En => (
                "08 · Collaboration Scope",
                "Research Collaboration, Compute &amp; Scoped Co-PoCs",
                "Targeted technical partnerships grounded in bare-metal silicon telemetry, Lean 4 (--trust=0) proofs, Pure-Rust model hygiene, and clean-room Co-PoC evidence.",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_EN,
                "Propose Research / Scoped Co-PoC →",
                "Security Disclosure (RFC 9116) →",
                LAB_LOCATION_EN,
            ),
        };
    let copoc_title_raw = copoc_protocol_title(site_lang);
    let cards_len: usize = COLLAB_TRACKS
        .iter()
        .enumerate()
        .map(|(idx, tr)| {
            let (t_raw, b_raw) = tr.text_for(site_lang);
            collab_card_byte_len(tr.tag, t_raw, b_raw, reveal_delay_class(idx))
        })
        .sum();
    let steps_len: usize = COPOC_STEPS
        .iter()
        .map(|st| {
            let (phase_raw, body_raw) = st.text_for(site_lang);
            copoc_step_byte_len(st.tag, phase_raw, body_raw)
        })
        .sum();
    let exact_bytes = COLLAB_SEC_OPEN.len()
        + kicker.len()
        + COLLAB_SEC_H2.len()
        + title.len()
        + COLLAB_SEC_SUB.len()
        + sub.len()
        + COLLAB_SEC_PILL.len()
        + CONTACT_EMAIL.len()
        + COLLAB_MAIL_QUERY.len()
        + CONTACT_EMAIL.len()
        + COLLAB_GRID_OPEN.len()
        + cards_len
        + COLLAB_COPOC_OPEN.len()
        + html_escaped_len(COPOC_PROTOCOL_KICKER)
        + COLLAB_COPOC_H3.len()
        + html_escaped_len(copoc_title_raw)
        + COLLAB_COPOC_GRID_OPEN.len()
        + steps_len
        + COLLAB_BOUNDARY_OPEN.len()
        + boundary_kicker.len()
        + COLLAB_BOUNDARY_LOC_SEP.len()
        + html_escaped_len(location)
        + COLLAB_BOUNDARY_P.len()
        + html_escaped_len(boundary_txt)
        + COLLAB_ACTIONS_PRI.len()
        + CONTACT_EMAIL.len()
        + COLLAB_MAIL_QUERY.len()
        + mail_cta.len()
        + COLLAB_ACTIONS_SEC.len()
        + SECURITY_EMAIL.len()
        + COLLAB_SEC_QUERY.len()
        + sec_cta.len()
        + COLLAB_SEC_CLOSE.len();
    let mut out = String::with_capacity(exact_bytes);
    out.push_str(COLLAB_SEC_OPEN);
    out.push_str(kicker);
    out.push_str(COLLAB_SEC_H2);
    out.push_str(title);
    out.push_str(COLLAB_SEC_SUB);
    out.push_str(sub);
    out.push_str(COLLAB_SEC_PILL);
    out.push_str(CONTACT_EMAIL);
    out.push_str(COLLAB_MAIL_QUERY);
    out.push_str(CONTACT_EMAIL);
    out.push_str(COLLAB_GRID_OPEN);
    for (idx, tr) in COLLAB_TRACKS.iter().enumerate() {
        let (t_raw, b_raw) = tr.text_for(site_lang);
        append_escaped_collab_card(&mut out, tr.tag, t_raw, b_raw, reveal_delay_class(idx));
    }
    out.push_str(COLLAB_COPOC_OPEN);
    push_html_escaped(&mut out, COPOC_PROTOCOL_KICKER);
    out.push_str(COLLAB_COPOC_H3);
    push_html_escaped(&mut out, copoc_title_raw);
    out.push_str(COLLAB_COPOC_GRID_OPEN);
    for step in &COPOC_STEPS {
        let (phase_raw, body_raw) = step.text_for(site_lang);
        append_escaped_copoc_step(&mut out, step.tag, phase_raw, body_raw);
    }
    out.push_str(COLLAB_BOUNDARY_OPEN);
    out.push_str(boundary_kicker);
    out.push_str(COLLAB_BOUNDARY_LOC_SEP);
    push_html_escaped(&mut out, location);
    out.push_str(COLLAB_BOUNDARY_P);
    push_html_escaped(&mut out, boundary_txt);
    out.push_str(COLLAB_ACTIONS_PRI);
    out.push_str(CONTACT_EMAIL);
    out.push_str(COLLAB_MAIL_QUERY);
    out.push_str(mail_cta);
    out.push_str(COLLAB_ACTIONS_SEC);
    out.push_str(SECURITY_EMAIL);
    out.push_str(COLLAB_SEC_QUERY);
    out.push_str(sec_cta);
    out.push_str(COLLAB_SEC_CLOSE);
    out
}

pub fn build_home_main(lang: &str) -> String {
    match SiteLang::from_tag(lang) {
        SiteLang::En => build_home_en_main(),
        SiteLang::Th => build_home_th_main(),
        SiteLang::Zh => build_home_zh_main(),
    }
}

#[cfg(test)]
mod tests {
    use super::build_collab_scope_section;
    use crate::ssot::{CONTACT_EMAIL, SECURITY_EMAIL};

    #[test]
    fn collab_section_escapes_html_and_forbids_inline_csp_or_legacy_domains() {
        let forbidden_ai = ["nohumanlab", "ai"].join(".");
        for tag in ["en", "th", "zh-Hans"] {
            let html = build_collab_scope_section(tag);
            assert_eq!(html.capacity(), html.len());
            let lower = html.to_ascii_lowercase();
            assert_eq!(html.matches("class=\"collab-card").count(), 4);
            assert_eq!(html.matches("class=\"collab-copoc-step\"").count(), 3);
            assert!(html.contains(&format!("mailto:{CONTACT_EMAIL}")));
            assert!(html.contains(&format!("mailto:{SECURITY_EMAIL}")));
            for forbidden_vec in [
                "<script",
                "style=",
                "javascript:",
                "onerror=",
                "onload=",
                "onclick=",
                "onmouseover=",
                "onfocus=",
            ] {
                assert!(
                    !lower.contains(forbidden_vec),
                    "CSP / attribute-injection vector `{forbidden_vec}` found in {tag} #collaborate"
                );
            }
            assert!(!lower.contains(&forbidden_ai));
        }
        let en = build_collab_scope_section("en");
        assert!(en.contains("Research Collaboration, Compute &amp; Scoped Co-PoCs"));
        assert!(en.contains("joint R&amp;D"));

        // Verify production collab card/step helpers neutralize untrusted XSS & attribute-breakout payloads.
        let mut inj_html = String::new();
        super::append_escaped_collab_card(
            &mut inj_html,
            "<ScRiPt>tag",
            "title\" onclick=alert(1)",
            "body' onerror=alert(2) style='x'>",
            "",
        );
        super::append_escaped_copoc_step(
            &mut inj_html,
            "00 // <IMG>",
            "Phase\" onload='x'",
            "Body<script>alert(3)</script>",
        );
        assert!(!inj_html.contains("<script") && !inj_html.contains("<ScRiPt"));
        assert!(!inj_html.contains("<IMG>"));
        assert!(inj_html.contains("&lt;ScRiPt&gt;tag"));
        assert!(inj_html.contains("&quot; onclick=alert(1)"));
        assert!(inj_html.contains("&#x27; onerror=alert(2) style=&#x27;x&#x27;&gt;"));
        assert!(inj_html.contains("00 // &lt;IMG&gt;"));
        assert!(inj_html.contains("Phase&quot; onload=&#x27;x&#x27;"));
        assert!(inj_html.contains("Body&lt;script&gt;alert(3)&lt;/script&gt;"));
    }
}

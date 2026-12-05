// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Thai home page markup with Strict Zero-Inline CSP, orphan-free Thai phrasing, and zero-CLS dimensions.

use crate::pages_home::{
    build_99pct_thesis_section, build_audit_receipt, build_bif_hud_html,
    build_collab_scope_section, build_rsi_trajectory_table, INVERSION_TWIN_HTML,
};
use crate::pages_horizons::build_horizons_section;
use crate::posts_catalog::{build_home_dossier_strip, POST_02_TH_PATH};
use crate::ssot::{
    html_text_with_nbsp, BENCH_DFLASH2_LAT_CUT_PCT, BENCH_DFLASH2_MERGE_SPEEDUP,
    BENCH_DFLASH2_SPEEDUP, BENCH_GATE_TAG, BENCH_H200_PROOF, BENCH_LEAN_PROVED_PCT,
    BENCH_LEAN_TAG, BENCH_MOE_LAT_CUT_PCT, BENCH_REPO_URL, BENCH_SCOPE_MOE, BENCH_SCOPE_VRAM_M,
    BENCH_SM90_TAG, BENCH_SPEEDUP_NUM, BENCH_VRAM_CUT_ABS, BENCH_VRAM_CUT_PCT, BENCH_VRAM_TAG,
    BIF_TH, GITHUB_ORG_URL, LAB_LOCATION_TH, SECTORS_TH, SGLANG_PR_55424_TAG,
    SGLANG_PR_55424_URL, SGLANG_PR_55476_TAG, SGLANG_PR_55476_URL, WASM_ASSET_PATH,
};
use crate::svg_assets::{
    gauge_3_svg, gauge_4_svg, GAUGE_1_SVG, GAUGE_2_SVG, SCHEMATIC_LOOP_SVG, SCHEMATIC_SIEVE_SVG,
    SCHEMATIC_SIM_SVG,
};

pub(crate) fn build_home_th_main() -> String {
    let g3 = gauge_3_svg();
    let g4 = gauge_4_svg();
    let horizons_html = build_horizons_section("th");
    let audit_receipt = build_audit_receipt("th");
    let s3_code = html_text_with_nbsp(SECTORS_TH[2].code);
    let s3_href = SECTORS_TH[2].href;
    let bif_hud_html = build_bif_hud_html(&BIF_TH);
    let rsi_trajectory_table = build_rsi_trajectory_table("th");
    let dossier_strip = build_home_dossier_strip("th");
    let thesis_99_html = build_99pct_thesis_section("th");
    let collab_scope = build_collab_scope_section("th");

    format!(
        r##"  <main id="main-content" class="page-shell">
    <section class="hero-grid" aria-label="ปรัชญาและเครื่องมือควบคุมผลลัพธ์">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · {LAB_LOCATION_TH} · Bounded Recursive Self-Improvement</div>
        <p class="hero-display" data-terminal-creed data-terminal-trigger="load" data-lead="We do not predict the future." data-strong="We author it." title="Click to replay terminal typing"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></p>
        <h1 class="hero-sub-motto">เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียน<span class="no-orphan">มันขึ้นมา</span></h1>
        <p class="hero-dek">
          ระบบวิวัฒน์โค้ดและเคอร์เนลอัตโนมัติภายใต้ด่านซิลิคอนจริงและ Lean 4 (--trust=0) ที่ AI แก้กติกาเองไม่ได้ — ทบต้นความเร็ว Hopper SM90 แตะ 1.01 PF/s และลดแรมชั่วคราว 39% <span class="no-orphan">โดยไม่หลอกผลตัวเอง</span>
        </p>
        <p class="hero-topology">
          <strong>{LAB_LOCATION_TH} · โครงสร้างแล็บ 1 · 6 · 1:</strong> ขับเคลื่อนด้วย <strong>มนุษย์ผู้ก่อตั้ง 1 คน</strong> (ผู้กำหนดทิศทางวิจัยและถือกุญแจอนุมัติออฟไลน์ Ed25519), <strong>ผู้รับรู้ดิจิทัลเฉพาะทาง 6 ตน (Digital Minds)</strong> (2 สมองแกนหลัก + 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ), และ <strong>เครื่องจักรพิสูจน์ความจริง 1 ระบบ (<code>Rehoboam</code> — Split-Trust Reality Engine)</strong> เครื่องมือไร้ตัวตนที่แยกขาดจากอำนาจเอเจนต์เพื่อชี้ขาดผลลัพธ์ด้วยซิลิคอนจริงและบทพิสูจน์ <span class="no-orphan"><code>Lean 4 (--trust=0)</code> เท่านั้น</span> <a class="hero-topology-link" href="/th/chronicle/#why-nohuman">แนวคิดตราสัญลักษณ์ V-Prism (1 · 6 · 1) →</a>
        </p>
        <div class="hero-actions">
          <a class="btn-primary" href="#research">ดูกรณีศึกษาจริง #01 ↓</a>
          <a class="btn-secondary" href="#open-source">หลักฐานสำหรับทีม CTO →</a>
        </div>
      </div>

      <div class="hero-art">
        <div id="hero-card-box" class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">REHOBOAM · WASM</span>
            <div class="instrument-modes" role="group" aria-label="สลับโหมดหน้าปัดควบคุมผลลัพธ์">
              <button id="mode-drift" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
              <button id="mode-enforce" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
            </div>
          </div>

          <div class="ring-stage">
            <canvas id="rehoboam-canvas" tabindex="0" role="button" data-wasm-src="{WASM_ASSET_PATH}" aria-label="หน้าปัดวงแหวน Rehoboam ควบคุมผลลัพธ์ กด Enter หรือ Space เพื่อสลับโหมด และลูกศรซ้ายขวาเพื่อสลับหมวด"></canvas>
            <noscript>
              <img class="noscript-img" src="/assets/og-card.svg" width="1200" height="630" alt="NoHuman Lab outcome architecture"/>
            </noscript>
          </div>

          <div class="sector-mobile-strip" role="group" aria-label="ตัวเลือกหมวดหมู่">
            <button class="sector-chip" type="button" data-sector-idx="0" aria-pressed="false">01 · จำลองอนาคต</button>
            <button class="sector-chip" type="button" data-sector-idx="1" aria-pressed="false">02 · กติกาล็อกตาย</button>
            <button class="sector-chip is-selected" type="button" data-sector-idx="2" aria-pressed="true">03 · คุมผลลัพธ์จริง</button>
            <button class="sector-chip" type="button" data-sector-idx="3" aria-pressed="false">04 · พิสูจน์สมการ</button>
          </div>

          <div class="hero-card-foot">
            <span id="sector-readout" aria-live="off">{s3_code}</span>
            <a id="sector-jump-link" class="sector-jump-btn" href="{s3_href}">เปิดดู →</a>
          </div>
        </div>
      </div>
    </section>

    <section class="open-section" aria-label="ผลลัพธ์ธุรกิจและรหัสพิสูจน์จริง">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">01 · Verified Foundation (Today’s 1%)</div>
          <h2 class="section-title">รากฐานที่พิสูจน์แล้ว (1% แรก) — เงื่อนไขตั้งต้นก่อนเดินเครื่อง 99%</h2>
          <p class="section-sub">ความเร็วเคอร์เนลเดี่ยวช่วง Prefill (M=8192), การลดแรมชั่วคราว, บทพิสูจน์คณิตศาสตร์ และด่านสกัดผลลวงคือบัตรผ่าน 1% แรกเพื่อไม่ให้ระบบหลอกตัวเอง ก่อนต่อยอดสู่สถาปัตยกรรมทบต้น 99% ทั้ง 5 แกนด้านล่าง</p>
        </div>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell" data-reveal>
          <div>
            <div class="ledger-idx">01 · ความเร็วเคอร์เนล SM90</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_SPEEDUP_NUM}" data-count-decimals="2">{BENCH_SPEEDUP_NUM}</span><span class="ledger-unit">×</span></div>
            <div class="ledger-exec">{BENCH_SCOPE_MOE} เทียบ Marlin (H200, {BENCH_SCOPE_VRAM_M})</div>
          </div>
          {GAUGE_1_SVG}
          <div class="ledger-tag">{BENCH_SM90_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d1" data-reveal>
          <div>
            <div class="ledger-idx">02 · ประหยัด Workspace VRAM</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_VRAM_CUT_ABS}" data-count-prefix="-" data-count-decimals="1">-{BENCH_VRAM_CUT_ABS}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">ลดแรมชั่วคราว MoE สูงสุด ({BENCH_SCOPE_VRAM_M})</div>
          </div>
          {GAUGE_2_SVG}
          <div class="ledger-tag">{BENCH_VRAM_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d2" data-reveal>
          <div>
            <div class="ledger-idx">03 · ไม่พึ่งความเชื่อลอยๆ</div>
            <div class="ledger-val"><span class="ledger-num" data-count-target="{BENCH_LEAN_PROVED_PCT}" data-count-decimals="0">{BENCH_LEAN_PROVED_PCT}</span><span class="ledger-unit">%</span></div>
            <div class="ledger-exec">พิสูจน์ด้วยคณิตศาสตร์แท้ ไม่มโน</div>
          </div>
          {g3}
          <div class="ledger-tag">{BENCH_LEAN_TAG}</div>
        </div>
        <div class="ledger-cell reveal-d3" data-reveal>
          <div>
            <div class="ledger-idx">04 · เกราะสกัดความพัง</div>
            <div class="ledger-val"><span class="ledger-num">10</span><span class="ledger-slash">/</span><span class="ledger-num">10</span></div>
            <div class="ledger-exec">จับภาพลวงตา AI ได้ก่อนขึ้นงานจริง</div>
          </div>
          {g4}
          <div class="ledger-tag">{BENCH_GATE_TAG}</div>
        </div>
      </div>
    </section>

    <section id="pipeline-trace" class="open-section" aria-label="จอกราฟสกัดความเสี่ยงธุรกิจ">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">02 · Interactive Risk Simulator</div>
          <h2 class="section-title">เกิดอะไรขึ้นเมื่อปล่อย AI ขึ้นงานจริงโดยไร้ด่านบังคับผลลัพธ์</h2>
        </div>
        <div class="instrument-modes" role="group" aria-label="สลับโหมดด่านสกัดความเสี่ยง">
          <button id="gate-open-btn" class="mode-btn is-drift" type="button" aria-pressed="false">Unchecked</button>
          <button id="gate-lock-btn" class="mode-btn is-active" type="button" aria-pressed="true">Enforced</button>
        </div>
      </div>
{bif_hud_html}
      <div class="bifurcation-stage reveal-d2" data-reveal>
        <canvas id="bifurcation-canvas" tabindex="0" role="button" aria-label="กราฟจำลองการตัดกิ่งความล้มเหลว กด Enter หรือ Space เพื่อสลับด่านควบคุม"></canvas>
      </div>
    </section>

    <section id="capabilities" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">03 · Bounded Recursive Self-Improvement</div>
          <h2 class="section-title">ลูปวิวัฒน์ตัวเองแบบแยกอำนาจตรวจ — ทบต้นความฉลาดโดยไม่โกงผล</h2>
          <p class="section-sub">AI ที่ปรับปรุงตัวเองแบบไร้ขอบเขตมักลงเอยด้วยการหลอกตัวชี้วัดตัวเอง — เราแยกตัวตรวจไว้บนซิลิคอนจริงและ Lean 4 เก็บกิ่ง Pareto ที่มีค่าไว้ต่อยอด และผ่าตัดโค้ดขยะทิ้งก่อนหมุนสู่เจเนอเรชันถัดไป</p>
        </div>
      </div>
      <div class="ledger-grid-3">
        <div class="instrument-card" data-reveal>
          <div class="inst-head"><span>01 · Mutate &amp; Pre-Sim</span><span>Offline Worlds</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIM_SVG}</div>
          <div class="inst-foot">
            <h3>เสนอสมมติฐานและตัดกิ่งพังล่วงหน้า</h3>
            <p class="inst-caption">ค้นหาเคอร์เนลรุ่นใหม่และจำลอง Pre-Mortem คัดตัวเลือกเสี่ยงพังทิ้งก่อนแตะซิลิคอนจริง</p>
          </div>
        </div>
        <div class="instrument-card reveal-d2" data-reveal>
          <div class="inst-head"><span>02 · Split-Trust Sieve</span><span>Lean 4 + H200</span></div>
          <div class="inst-schematic">{SCHEMATIC_SIEVE_SVG}</div>
          <div class="inst-foot">
            <h3>แยกตัวตรวจไว้นอกเอื้อมมือ AI</h3>
            <p class="inst-caption">ล็อกด่านฟิสิกส์ซิลิคอนและสมการ Lean 4 (--trust=0) แยกขาด ปิดทาง AI โกงข้อสอบตัวเอง</p>
          </div>
        </div>
        <div class="instrument-card reveal-d4" data-reveal>
          <div class="inst-head"><span>03 · Compound Loop</span><span>Pareto + Purge</span></div>
          <div class="inst-schematic">{SCHEMATIC_LOOP_SVG}</div>
          <div class="inst-foot">
            <h3>กู้กิ่ง Pareto และส่งต่อรุ่นถัดไป</h3>
            <p class="inst-caption">เก็บกลไกลดแรม -39% จากรอบที่ตกเกณฑ์ไว้ต่อยอด พร้อมผ่าตัดโค้ดขยะก่อนวิวัฒน์รอบใหม่</p>
          </div>
        </div>
      </div>
{rsi_trajectory_table}
    </section>

    <section id="research" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">04 · Case Study #01</div>
          <h2 class="section-title">เมื่อ AI อ้างว่าเร็วขึ้น +28% — แต่ด่านของเราจับได้ก่อนว่าจะทำระบบจริงพัง -12.5%</h2>
        </div>
      </div>
      <div class="dossier-split reveal-d1" data-reveal>
        <div class="dossier-meta-pane">
          <div>
            <div class="post-meta">
              <span>2026-11-24</span>
              <span class="badge-intercept">สกัดความพัง -12.5%</span>
              <span class="badge-sealed">งบตรวจสอบ $0.14</span>
            </div>
            <h3>
              <a href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/">เบื้องหลังด่านบังคับผลลัพธ์สั่ง "โยนทิ้ง" แพตช์ที่ชนะในแล็บ +28% ก่อนขึ้นระบบจริง</a>
            </h3>
            <p class="dossier-exec-note">แม้แต่ AI ขั้นสูงก็หลงสร้างภาพลวงตาในห้องแล็บได้ — ด่านอิสระของเราตรวจจับอาการช้าลง -12.53% และเมมโมรีรั่ว 3.0 GiB ได้ก่อนขึ้นระบบจริง ด้วยต้นทุนตรวจเพียง $0.14</p>
          </div>
          <div class="dossier-actions">
            <a class="btn-primary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap-th/">อ่านกรณีศึกษาฉบับเต็ม →</a>
            <a class="btn-secondary" href="/posts/2026-11-24-bounded-rsi-h100-to-h200-trap/">English →</a>
          </div>
        </div>
        <div class="dossier-visual-pane">
          {INVERSION_TWIN_HTML}
          {audit_receipt}
        </div>
      </div>
{dossier_strip}
    </section>

    <section id="open-source" class="open-section">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">05 · สำหรับทีม CTO และวิศวกรตรวจสอบย้อนกลับ</div>
          <h2 class="section-title">หลักฐานเปิดสาธารณะ (พิสูจน์ซ้ำได้ด้วยตนเอง)</h2>
          <p class="section-sub">เผยแพร่ผลวัดบนฮาร์ดแวร์จริง ล็อก PTXAS และรหัสยืนยัน SHA-256 วันนี้ — พัฒนาเป็นเคอร์เนลสาย Upstream SGLang พร้อมระบุขอบเขตการวัดผลชัดทุกตัวเลข ไร้ register spill และผ่านด่านตรวจสอบย้อนกลับทุกชิ้น</p>
        </div>
        <a class="pill-btn" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">github.com/nohumanlab ↗</a>
      </div>
      <table class="okc-table reveal-d1" data-reveal>
        <thead>
          <tr>
            <th>#</th>
            <th>ชุดโค้ดพิสูจน์</th>
            <th>ขอบเขตและผลลัพธ์จริง</th>
            <th>หลักฐานทางวิศวกรรม</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          <tr>
            <td class="okc-idx">01</td>
            <td class="okc-name"><a href="{BENCH_REPO_URL}" target="_blank" rel="noopener noreferrer">hopper-nvfp4-moe-bench ↗</a> <span class="ep-tag is-verified">H200 SM90 · พิสูจน์แล้ว</span></td>
            <td class="okc-impact">เคอร์เนล NVFP4 MoE เร็วกว่า Marlin {BENCH_SPEEDUP_NUM}× · ลด Scratch VRAM {BENCH_VRAM_CUT_PCT}</td>
            <td class="okc-proof">{BENCH_H200_PROOF}</td>
            <td><a class="pill-btn" href="{POST_02_TH_PATH}">แฟ้ม #02 →</a></td>
          </tr>
          <tr>
            <td class="okc-idx">02</td>
            <td class="okc-name"><a href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">moe_align &amp; silu_and_mul ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55424_TAG}</span></td>
            <td class="okc-impact">ลดเวลาหน่วงเคอร์เนล MoE ลง {BENCH_MOE_LAT_CUT_PCT}</td>
            <td class="okc-proof">SGLang PR #55424 · H200 SXM · max_err = 0.0 · รองรับทุกโมเดล MoE</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55424_URL}" target="_blank" rel="noopener noreferrer">PR #55424 ↗</a></td>
          </tr>
          <tr>
            <td class="okc-idx">03</td>
            <td class="okc-name"><a href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">dflash2-lattice-selector ↗</a> <span class="ep-tag is-verified">{SGLANG_PR_55476_TAG}</span></td>
            <td class="okc-impact">ลดเวลาหน่วง Selector+Walk ลง {BENCH_DFLASH2_LAT_CUT_PCT} ({BENCH_DFLASH2_SPEEDUP}) · TP Merge {BENCH_DFLASH2_MERGE_SPEEDUP}</td>
            <td class="okc-proof">SGLang PR #55476 · RTX 4000 Ada SM89 (1.14× H200) · ผ่านเทสต์ CUDA 35/35</td>
            <td><a class="pill-btn" href="{SGLANG_PR_55476_URL}" target="_blank" rel="noopener noreferrer">PR #55476 ↗</a></td>
          </tr>
        </tbody>
      </table>
    </section>

{thesis_99_html}

{horizons_html}

{collab_scope}

    <section class="sovereign-epigraph" aria-label="ปรัชญาประจำแล็บ">
      <div class="epigraph-kicker" data-reveal>NoHuman Lab · Sovereign Creed</div>
      <blockquote class="epigraph-quote reveal-d1" data-reveal data-terminal-creed data-terminal-trigger="view" data-lead="We do not predict the future." data-strong="We author it." title="Click to replay terminal typing"><span class="creed-ghost"><span class="creed-prompt" aria-hidden="true">&gt; </span>We do not predict the future. <strong>We author it.</strong></span><span class="creed-live" aria-hidden="true"></span></blockquote>
      <p class="epigraph-sub reveal-d2" data-reveal>เราไม่ได้ทำนายอนาคต แต่เราเป็นผู้เขียนมันขึ้นมา</p>
      <nav class="epigraph-next reveal-d3" data-reveal aria-label="อ่านบทความวิจัยและจุดกำเนิดแล็บต่อ">
        <a class="btn-primary" href="{POST_02_TH_PATH}">อ่านแฟ้ม #02: เคอร์เนล 1.01 PF/s NVFP4 (8 นาที) →</a>
        <a class="btn-secondary" href="/th/posts/">คลังแฟ้มวิจัยทั้งหมด →</a>
        <a class="btn-secondary" href="/th/chronicle/">บันทึกจุดกำเนิดแล็บ (4 นาที) →</a>
        <a class="btn-secondary" href="{GITHUB_ORG_URL}" target="_blank" rel="noopener noreferrer">ตรวจโค้ดบน GitHub ↗</a>
      </nav>
    </section>
  </main>"##
    )
}

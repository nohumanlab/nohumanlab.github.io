// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Shared home page components and EN/TH dispatcher (`pages_home_en` & `pages_home_th`).

use crate::markdown::html_escape;
use crate::pages_home_en::build_home_en_main;
use crate::pages_home_th::build_home_th_main;
use crate::pages_home_zh::build_home_zh_main;
use crate::ssot::{
    html_text_with_nbsp, BifLabels, SiteLang, BENCH_PPL_GATE_PCT, BENCH_VRAM_CUT_PCT,
    COLLAB_BOUNDARY_EN, COLLAB_BOUNDARY_TH, COLLAB_BOUNDARY_ZH, COLLAB_TRACKS, CONTACT_EMAIL,
    LAB_LOCATION_EN, LAB_LOCATION_TH, LAB_LOCATION_ZH, RSI_GEN0_PERF, RSI_GEN1_GATE,
    RSI_GEN2_PERF, RSI_GEN3_PERF, RSI_GEN4_PERF, SECURITY_EMAIL,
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

pub(crate) fn build_collab_scope_section(lang: &str) -> String {
    let site_lang = SiteLang::from_tag(lang);
    let (kicker, title, sub, boundary_kicker, boundary_txt, mail_cta, sec_cta, location) =
        match site_lang {
            SiteLang::Th => (
                "07 · Collaboration Scope",
                "ขอบเขตความร่วมมือวิจัยและทดสอบเชิงประจักษ์",
                "เปิดรับความร่วมมือทางวิศวกรรมที่วัดผลบนฮาร์ดแวร์และสมการจริงภายใต้กรอบความโปร่งใส Zero False-Green",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_TH,
                "ส่งข้อเสนอความร่วมมือวิจัย →",
                "แจ้งช่องโหว่ (RFC 9116) →",
                LAB_LOCATION_TH,
            ),
            SiteLang::Zh => (
                "07 · Collaboration Scope",
                "科研合作、算力共建与独立审计范围",
                "面向注重裸金属硅片实测、Lean 4 (--trust=0) 形式化证明与零虚假绿灯透明度的研发机构、算力伙伴与深度科技投资方开放合作。",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_ZH,
                "发起科研或投资交流 →",
                "安全漏洞披露（RFC 9116） →",
                LAB_LOCATION_ZH,
            ),
            SiteLang::En => (
                "07 · Collaboration Scope",
                "Research Collaboration & Hardware Scope",
                "Targeted technical partnerships grounded in bare-metal silicon telemetry, Lean 4 (--trust=0) proofs, and open empirical reproducibility.",
                "LAB BOUNDARY · 1 · 6 · 1",
                COLLAB_BOUNDARY_EN,
                "Propose a Research Collaboration →",
                "Security Disclosure (RFC 9116) →",
                LAB_LOCATION_EN,
            ),
        };
    let mut cards = String::new();
    for (idx, tr) in COLLAB_TRACKS.iter().enumerate() {
        let rev_cls = match idx {
            1 => " reveal-d1",
            2 => " reveal-d2",
            _ => "",
        };
        let (t_raw, b_raw) = match site_lang {
            SiteLang::Th => (tr.title_th, tr.body_th),
            SiteLang::Zh => (tr.title_zh, tr.body_zh),
            SiteLang::En => (tr.title_en, tr.body_en),
        };
        let t_esc = html_escape(t_raw);
        let b_esc = html_escape(b_raw);
        let tag_esc = html_escape(tr.tag);
        cards.push_str(&format!(
            r##"        <article class="collab-card{rev_cls}" data-reveal>
          <span class="collab-tag">{tag_esc}</span>
          <h3>{t_esc}</h3>
          <p>{b_esc}</p>
        </article>
"##
        ));
    }
    let b_esc = html_escape(boundary_txt);
    let loc_esc = html_escape(location);
    format!(
        r##"    <section id="collaborate" class="open-section" aria-labelledby="collab-heading">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">{kicker}</div>
          <h2 id="collab-heading" class="section-title">{title}</h2>
          <p class="section-sub">{sub}</p>
        </div>
        <a class="pill-btn" href="mailto:{CONTACT_EMAIL}?subject=Research%20Collaboration%20%E2%80%94%20NoHuman%20Lab">{CONTACT_EMAIL}</a>
      </div>
      <div class="collab-grid">
{cards}      </div>
      <div class="collab-boundary reveal-d2" data-reveal>
        <div class="collab-boundary-copy">
          <span class="audit-receipt-kicker">{boundary_kicker} · {loc_esc}</span>
          <p>{b_esc}</p>
        </div>
        <div class="collab-boundary-actions">
          <a class="btn-primary" href="mailto:{CONTACT_EMAIL}?subject=Research%20Collaboration%20%E2%80%94%20NoHuman%20Lab">{mail_cta}</a>
          <a class="btn-secondary" href="mailto:{SECURITY_EMAIL}?subject=Security%20Disclosure%20%E2%80%94%20NoHuman%20Lab">{sec_cta}</a>
        </div>
      </div>
    </section>"##
    )
}

pub fn build_home_main(lang: &str) -> String {
    match SiteLang::from_tag(lang) {
        SiteLang::En => build_home_en_main(),
        SiteLang::Th => build_home_th_main(),
        SiteLang::Zh => build_home_zh_main(),
    }
}

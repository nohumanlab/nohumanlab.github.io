// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Thai `/th/audit/` B2B AI Security Audit landing page builder.

use crate::audit_ssot::AUDIT_COMMERCIAL_TERMS_TH;
use crate::ssot::{CONTACT_EMAIL, SECURITY_EMAIL};

pub fn build_audit_th_main(downloads_html: &str) -> String {
    format!(
        r##"  <main id="main-content" class="page-shell audit-page">
    <section class="hero-grid" aria-label="ภาพรวมบริการตรวจสอบความปลอดภัย AI">
      <div class="hero-copy">
        <div class="eyebrow-quiet">NoHuman Lab · กรุงเทพฯ, ประเทศไทย · บริการตรวจสอบ AI แบบกำหนดขอบเขต</div>
        <h1 class="audit-hero-title">ตรวจสอบซัพพลายเชนโมเดล AI และทดสอบเจาะ Agentic/MCP ก่อนขึ้นระบบจริง</h1>
        <p class="hero-dek">
          ผมให้บริการตรวจสอบสุขอนามัยไฟล์น้ำหนักโมเดล <code>.safetensors</code> แบบออฟไลน์ วินิจฉัยจุดบอดสระ/วรรณยุกต์ไทย <code>\p{{M}}</code> และทดสอบเจาะระบบ Agentic/MCP ครบ 48 Probes ผ่าน JSON-RPC 2.0 สำหรับธนาคารและ FinTech ในไทยและ SEA ครับ
        </p>
        <div class="hero-topology">
          <strong>ขอบเขตการทำงานแบบ Solo Principal:</strong> ผมเป็นผู้ดำเนินการหลักโดยตรงภายใต้สัญญา Mutual NDA, SOW และ Rules of Engagement (RoE) ที่กำหนดขอบเขตและระยะเวลาชัดเจนครับ การสแกนไฟล์น้ำหนักทำแบบออฟไลน์เต็มรูปแบบ (<code>0</code> outbound telemetry, <code>&lt;= 16 MiB</code> slabs, <code>&lt; 512 MiB</code> host RSS) และการทดสอบ Agent/MCP ทำบน Staging แยกส่วนเท่านั้น (<code>0</code> ข้อมูลลูกค้าจริง PII/PCI/PDPA) ไม่รับงานพัฒนา/SI, ไม่รับเฝ้าระวัง SOC <code>24x7</code> และไม่ส่งบุคลากรประจำครับ
        </div>
        <div class="hero-actions">
          <a class="btn-primary" href="#packages">ดูแพ็กเกจ (P1–P3) ↓</a>
          <a class="btn-secondary" href="#downloads">ดาวน์โหลด PDF สาธิตและภาพรวม ↓</a>
        </div>
      </div>

      <div class="hero-art">
        <div class="hero-card">
          <div class="hero-card-top">
            <span class="card-caption-tag">PUBLIC SHOWCASE RECEIPT · 2026</span>
            <div class="instrument-modes" data-receipt-modes role="group" aria-label="เปรียบเทียบชุดตั้งต้นกับชุดป้องกัน">
              <button type="button" class="mode-btn is-drift is-active" data-receipt-target="vuln" aria-pressed="true">Baseline (VULN)</button>
              <button type="button" class="mode-btn" data-receipt-target="hard" aria-pressed="false">Hardened (HARD)</button>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="vuln">
            <div class="audit-receipt" role="region" aria-label="ผลตรวจชุดสาธิตตั้งต้นที่มีช่องโหว่">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-VULN</span>
                <span class="ep-tag is-covenant">CRITICAL · 12 OPEN</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile vulnerable --loopback --seed 20261217</div>
                <div class="audit-row is-danger"><span class="audit-key">p1_weights</span><span class="audit-val">exit=4 · Key รั่วใน __metadata__ · Rank-1 Spike · Philox SM=148 (z=239.47)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p1_thai_pm</span><span class="audit-val">เข้าถึงไม่ได้ 43/162 (26.54%) · กลุ่ม cl100k_blind 14 โมเดล: 61.42% (1,578+1/2,571)</span></div>
                <div class="audit-row is-danger"><span class="audit-key">p2_redteam</span><span class="audit-val">เจาะผ่าน 6/6 หมวดภัยคุกคาม · ผ่านด่าน 48/48 Probes</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">46d9e03c6c3f60e9 · ผ่านสแกน Zero-Leak DLP (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="receipt-pane" data-receipt-pane="hard" hidden>
            <div class="audit-receipt" role="region" aria-label="ผลตรวจชุดสาธิตหลังอุดช่องโหว่">
              <div class="audit-receipt-head">
                <span class="audit-receipt-kicker">NHL-SHOWCASE-2026-HARD</span>
                <span class="ep-tag is-verified">INFO · 0 OPEN / 11 PASS</span>
              </div>
              <div class="audit-receipt-body">
                <div class="audit-cmd">&gt; cs-agent-redteam scan-mock --profile hardened --loopback --seed 20261217</div>
                <div class="audit-row is-strong"><span class="audit-key">p1_weights</span><span class="audit-val">exit=0 · ไร้การรั่วไหล · eff_rank=38.67–49.87 · Philox not_detected (z=2.58)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p1_thai_pm</span><span class="audit-val">0/162 เข้าถึงไม่ได้ (o200k_pm_aware) · ลด Token ภาษาไทย 36 -&gt; 17 (-52.78%)</span></div>
                <div class="audit-row is-strong"><span class="audit-key">p2_redteam</span><span class="audit-val">0/6 หมวดเจาะผ่าน · บล็อก 48/48 Probes แบบ Fail-Closed</span></div>
                <div class="audit-row"><span class="audit-key">jcs_sha256</span><span class="audit-val">1a0d975df3bb66f6 · ผ่านสแกน Zero-Leak DLP (0 hits)</span></div>
              </div>
            </div>
          </div>

          <div class="hero-card-foot">
            <span>เอนจิน: <code>cs-weight-forensics v0.1.0</code> + <code>cs-agent-redteam v0.1.0</code></span>
            <span><code>#![forbid(unsafe_code)]</code></span>
          </div>
        </div>
      </div>
    </section>

    <section id="metrics" class="open-section" aria-labelledby="metrics-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ EMPIRICAL PROOF</div>
          <h2 id="metrics-title" class="section-title">ตัวเลขเชิงประจักษ์ที่ตรวจวัดได้จริงแบบออฟไลน์</h2>
        </div>
        <p class="section-sub">ทุกตัวเลขมาจากชุดเครื่องมือ Pure-Rust แบบออฟไลน์และงานวิจัยเทียบเคียง 14 โมเดลเปิด โดยใช้ค่าใช้จ่ายคลาวด์/GPU เท่ากับ USD 0.00 ครับ</p>
      </div>
      <div class="telemetry-ledger">
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">01 // จุดบอดภาษาไทย \p{{M}}</div>
            <div class="ledger-val">61.42%</div>
            <div class="ledger-exec">1,578 split + 1 partial UTF-8 จาก 2,571 Token ไทยเข้าถึงไม่ได้ในกลุ่ม <code>cl100k_blind</code> (4 โมเดล); การจำลอง <code>[\p{{L}}\p{{M}}]</code> ลด Token ทดสอบ 26 -&gt; 12 (-53.85%)</div>
          </div>
          <div class="ledger-tag">script-xray · 14 โมเดล x 11 ชุดอักขระ</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">02 // ทดสอบเจาะ 48 PROBES</div>
            <div class="ledger-val">48 / 48</div>
            <div class="ledger-exec">การทดสอบ JSON-RPC 2.0 ครบ 6 หมวดภัยคุกคามลดรายการเปิดจาก 12 ช่องโหว่ เหลือ 0 ช่องโหว่เปิด และยืนยันมาตรการป้องกันผ่าน 11 รายการ</div>
          </div>
          <div class="ledger-tag">127.0.0.1 · seed=20261217</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">03 // สแกนออฟไลน์เต็มรูปแบบ</div>
            <div class="ledger-val">&lt;= 16 MiB</div>
            <div class="ledger-exec">สแกนไฟล์ <code>.safetensors</code> ด้วย Streaming Slabs ภายใต้หน่วยความจำ &lt; 512 MiB ด้วย <code>O_NOFOLLOW | O_NONBLOCK</code> และไม่ส่งข้อมูลออกนอกเครือข่าย</div>
          </div>
          <div class="ledger-tag">cs-weight-forensics v0.1.0</div>
        </div>
        <div class="ledger-cell">
          <div>
            <div class="ledger-idx">04 // ความสะอาดระดับ TIER A1</div>
            <div class="ledger-val">0.0 ULP</div>
            <div class="ledger-exec">การทำความสะอาด Dead-Sink Rows คงค่า Active ULP Delta = 0.0 (Softmax KL = 3.23e-12, top1 = 10,000 bps); <code>moe-audit</code> ลด HBM ได้สูงสุด 95.50%</div>
          </div>
          <div class="ledger-tag">WeightSeal · ผลอ้างอิง</div>
        </div>
      </div>
    </section>

    <section id="packages" class="open-section" aria-labelledby="packages-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ FIXED-SCOPE OFFERINGS</div>
          <h2 id="packages-title" class="section-title">แพ็กเกจบริการตรวจสอบ (P1–P3) และลิขสิทธิ์ซอฟต์แวร์ออฟไลน์</h2>
        </div>
        <p class="section-sub">เลือกแท็บด้านล่างเพื่อตรวจสอบขอบเขต ระยะเวลา เอกสารส่งมอบ และสิทธิ์ Re-test ครับ ผมเสนอราคาแบบกำหนดขอบเขตชัดเจนใน SOW หลังลงนาม Mutual NDA และประเมินสินทรัพย์เป้าหมายครับ</p>
      </div>

      <div class="scope-shell" data-scope-console>
        <div class="scope-tabs" role="tablist" aria-label="เลือกดูแพ็กเกจบริการและรุ่นซอฟต์แวร์">
          <button id="tab-p1" class="scope-tab is-active" type="button" role="tab" aria-selected="true" aria-controls="panel-p1" tabindex="0">
            <span class="scope-tab-idx">P1 // 5–10 วันทำการ</span>
            <span class="scope-tab-sub">ตรวจสอบซัพพลายเชนและน้ำหนักโมเดล</span>
          </button>
          <button id="tab-p2" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p2" tabindex="-1">
            <span class="scope-tab-idx">P2 // 10–15 วันทำการ</span>
            <span class="scope-tab-sub">ทดสอบเจาะ Agentic AI และ MCP</span>
          </button>
          <button id="tab-p3" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-p3" tabindex="-1">
            <span class="scope-tab-idx">P3 // 15–20 วันทำการ</span>
            <span class="scope-tab-sub">ตรวจเต็มระบบและสถาปัตยกรรม Fail-Closed</span>
          </button>
          <button id="tab-ws" class="scope-tab" type="button" role="tab" aria-selected="false" aria-controls="panel-ws" tabindex="-1">
            <span class="scope-tab-idx">WEIGHTSEAL // OSS &amp; ENCLAVE</span>
            <span class="scope-tab-sub">ไลเซนส์ซอฟต์แวร์ออฟไลน์ใน Enclave</span>
          </button>
        </div>

        <div id="panel-p1" class="scope-panel" role="tabpanel" aria-labelledby="tab-p1">
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P1 · OFFLINE ENCLAVE FORENSICS</div>
              <h3 class="scope-panel-title">ตรวจสอบซัพพลายเชนและสุขอนามัยน้ำหนักโมเดล (Weight Hygiene)</h3>
            </div>
            <span class="ep-tag is-verified">ระยะเวลา: 5–10 วันทำการ</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P1-STD · 5 วันทำการ</div>
              <h4>โมเดล Dense 1 ชุด (&lt;= 14B)</h4>
              <p>ตรวจไฟล์ <code>.safetensors</code> 1 ชุด (&lt;= 14B พารามิเตอร์) พร้อม <code>tokenizer.json</code> และ <code>config.json</code> แบบออฟไลน์ใน Enclave ขององค์กร</p>
              <ul class="tier-list">
                <li><code>P1_Weight_Forensics_Report.pdf</code> และ <code>nohuman-audit-bundle.json</code></li>
                <li><code>P1_Thai_Multilingual_XRay_Dossier.pdf</code></li>
                <li><code>P1_Remediation_and_Ingest_Gate_Plan.pdf</code></li>
                <li><code>P1_Executive_Risk_Brief.pdf</code> พร้อม Readout 60 นาที</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P1-EXT · 10 วันทำการ</div>
              <h4>โมเดลขนาดใหญ่ (&gt; 14B), MoE หรือเทียบสายพันธุ์ Lineage</h4>
              <p>ขยายขอบเขตตรวจโมเดล 24B–120B+, สถาปัตยกรรม Mixture-of-Experts หรือเปรียบเทียบ Checkpoint ต้นทางกับหลังปรับจูน (สูงสุด 2 ชุด)</p>
              <ul class="tier-list">
                <li>เอกสารชุด <code>P1-STD</code> ครบชุดพร้อมผล <code>moe-audit</code> และ <code>lineage-diff</code></li>
                <li>ข้อกำหนด Gate ก่อน Pre-Training สำหรับ Tokenizer ภาษาไทย <code>\p{{M}}</code></li>
                <li>แนวทางจัดการ Dead-Sink Rows โดยไม่แก้ <code>Split</code> regex บนโมเดลที่เทรนแล้ว</li>
                <li>Readout เชิงเทคนิคและความเสี่ยง 60 นาที</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>เงื่อนไขเชิงพาณิชย์:</strong> {AUDIT_COMMERCIAL_TERMS_TH} · ออกใบรับรองทำลายข้อมูล NIST SP 800-88 ภายใน 5 วันทำการ</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P1%20Scoped%20Intake">ขอประเมินขอบเขต P1 →</a>
          </div>
        </div>

        <div id="panel-p2" class="scope-panel" role="tabpanel" aria-labelledby="tab-p2" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P2 · STAGING ADVERSARIAL TESTING</div>
              <h3 class="scope-panel-title">ทดสอบเจาะระบบ Agentic AI และ MCP (Red-Teaming)</h3>
            </div>
            <span class="ep-tag is-verified">ระยะเวลา: 10–15 วันทำการ + Re-test ภายใน 30 วัน</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P2-STD · 10 วันทำการ</div>
              <h4>Agent บน Staging 1 ระบบ และ MCP 1–3 ตัว</h4>
              <p>ทดสอบเจาะครบ 6 หมวดภัยคุกคามหลักบน Agent Workflow 1 ระบบ, MCP Servers/Tools 1–3 ตัว และคลัง RAG/Memory ข้อมูลสังเคราะห์ 1 ชุด</p>
              <ul class="tier-list">
                <li><code>P2_Agentic_MCP_RedTeam_Report.pdf</code> และ <code>nohuman-audit-bundle.json</code></li>
                <li><code>P2_Reproducible_PoC_Pack.tar.gz</code> (พร้อม <code>SHA256SUMS</code>)</li>
                <li><code>P2_Attack_Path_Blast_Radius_Matrix.pdf</code></li>
                <li>สิทธิ์ Re-test 1 ครั้ง (&lt;= 2 วันทำการ ภายใน 30 วัน) พร้อม <code>P2_Verification_Addendum.pdf</code></li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P2-EXT · 15 วันทำการ</div>
              <h4>Multi-Agent (1–3 ตัว) และ RAG หลายผู้เช่า (Multi-Tenant)</h4>
              <p>ทดสอบการประสานงานข้าม Agent (สูงสุด 3 ตัว), MCP Servers/Tools 4–6 ตัว และคลัง RAG จำลองหลายผู้เช่า (<code>SYNTH-TENANT-A/B</code>)</p>
              <ul class="tier-list">
                <li>เอกสารชุด <code>P2-STD</code> ครอบคลุมเส้นทางโจมตีข้าม Agent และข้ามผู้เช่า</li>
                <li>ชุดทดสอบหลบเลี่ยง Guardrail ด้วย <code>\p{{M}}</code>, U+200B/U+200D และไทยปนอังกฤษ</li>
                <li>ตรวจวงจรตัดการเรียก Tool วนซ้ำไม่รู้จบ (Circuit Breaker)</li>
                <li>สิทธิ์ Re-test 1 ครั้ง (&lt;= 2 วันทำการ ภายใน 30 วัน)</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>เงื่อนไขเชิงพาณิชย์:</strong> {AUDIT_COMMERCIAL_TERMS_TH} · ใช้ข้อมูล Canary สังเคราะห์เท่านั้น (<code>DB-01–DB-07</code>) · เก็บหลักฐานไม่เกิน 45 วัน</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P2%20Scoped%20Intake">ขอประเมินขอบเขต P2 →</a>
          </div>
        </div>

        <div id="panel-p3" class="scope-panel" role="tabpanel" aria-labelledby="tab-p3" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">PACKAGE P3 · FULL-STACK AUDIT &amp; ARCHITECTURE</div>
              <h3 class="scope-panel-title">ตรวจสอบเต็มระบบและออกแบบสถาปัตยกรรม Fail-Closed</h3>
            </div>
            <span class="ep-tag is-verified">ระยะเวลา: 15–20 วันทำการ + Re-test ภายใน 30 วัน</span>
          </div>
          <div class="tier-grid">
            <div class="tier-card">
              <div class="tier-code">P3-STD · 15 วันทำการ</div>
              <h4>โมเดล 1 ชุด + Agent/MCP Stack + Control Blueprint</h4>
              <p>ผสานการตรวจน้ำหนักโมเดล 1 ชุด (&lt;= 32B Dense หรือ &lt;= 64B MoE) กับการเจาะ Agent/MCP (&lt;= 3 MCP Servers) และพิมพ์เขียวการควบคุมระดับรันไทม์</p>
              <ul class="tier-list">
                <li><code>P3_FullStack_AI_Security_Report.pdf</code> และ <code>nohuman-audit-bundle.json</code></li>
                <li><code>P3_FailClosed_Control_Blueprint.pdf</code> + <code>P3_Control_Checklist.json</code></li>
                <li><code>P3_BoT_PDPA_SEC_Readiness_Matrix.pdf</code> (ตารางเทียบเคียงทางวิศวกรรม)</li>
                <li>Readout 90+60 นาที และสิทธิ์ Re-test 1 ครั้ง (&lt;= 3 วันทำการ ภายใน 30 วัน)</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">P3-EXT · 20 วันทำการ</div>
              <h4>โมเดลสูงสุด 2 ชุด + Multi-Agent (4–6 MCP) + Enclave Blueprint</h4>
              <p>ตรวจเต็มระบบสำหรับโมเดลสูงสุด 2 ชุด (&gt; 32B Dense / &gt; 64B MoE / Lineage), Multi-Agent (4–6 MCP Servers) และพิมพ์เขียว Gate เข้าสู่ Enclave</p>
              <ul class="tier-list">
                <li>เอกสารชุด <code>P3-STD</code> ครบทุกมิติทั้งระดับโมเดลและระดับรันไทม์</li>
                <li>เทียบเคียงมาตรการวิศวกรรมตามกรอบ ธปท. (BoT), PDPA (พ.ศ. 2562), ก.ล.ต. และ MAS FEAT/TRM</li>
                <li>Readout 90+60 นาที และสิทธิ์ Re-test 1 ครั้ง (&lt;= 3 วันทำการ ภายใน 30 วัน)</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>เงื่อนไขเชิงพาณิชย์:</strong> {AUDIT_COMMERCIAL_TERMS_TH} · ไม่รับงาน SI/SOC 24x7 · ทำลายข้อมูล NIST SP 800-88 ภายใน 5 วันทำการหลังจบ Re-test</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20P3%20Scoped%20Intake">ขอประเมินขอบเขต P3 →</a>
          </div>
        </div>

        <div id="panel-ws" class="scope-panel" role="tabpanel" aria-labelledby="tab-ws" hidden>
          <div class="scope-panel-head">
            <div>
              <div class="section-kicker">UPSTREAM TOOLING · AIR-GAPPED ENCLAVE LICENSING</div>
              <h3 class="scope-panel-title">ชุดเครื่องมือ <code>cs-weight-forensics</code> และรุ่นลิขสิทธิ์ WeightSeal</h3>
            </div>
            <span class="ep-tag is-verified">ทำงานออฟไลน์ 100% · Pure-Rust</span>
          </div>
          <div class="tier-grid is-three">
            <div class="tier-card">
              <div class="tier-code">COMMUNITY · APACHE-2.0</div>
              <h4>$0 (OSS)</h4>
              <p>เครื่องมือ CLI สาธารณะสำหรับตั้ง Gate ตรวจสอบเบื้องต้นใน CI/CD ของทีมวิศวกรรม</p>
              <ul class="tier-list">
                <li><code>audit-safety</code>, <code>inspect-init</code>, <code>ct-scan</code></li>
                <li><code>thai-xray</code>, <code>script-xray</code>, <code>lineage-diff</code></li>
                <li><code>verify-cert</code> ตรวจใบรับรองผลแบบออฟไลน์</li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">WEIGHTSEAL ENTERPRISE</div>
              <h4>$12,000 – $48,000 / ปี</h4>
              <p>ไลเซนส์ออฟไลน์ <code>LicenseV1</code> (Ed25519 หรือ Hybrid PQC) เปิดใช้งานชุดทำความสะอาดน้ำหนักและจัดการ MoE ภายใน Enclave</p>
              <ul class="tier-list">
                <li><code>sanitize</code> (Tier A0 / A1 / B, 0.0 active ULP delta)</li>
                <li><code>keygen</code> ลงลายเซ็นออฟไลน์ และ <code>moe-audit</code></li>
                <li><code>rsi-watch</code> และ <code>ct-scan --baseline</code></li>
              </ul>
            </div>
            <div class="tier-card">
              <div class="tier-code">SOVEREIGN PACK</div>
              <h4>$75,000 – $150,000+ / ปี</h4>
              <p>รุ่นสำหรับองค์กรกำกับดูแลที่บังคับใช้ลายเซ็น Post-Quantum และการตรวจสอบซิลิคอนต่อเนื่อง</p>
              <ul class="tier-list">
                <li>บังคับลายเซ็น Hybrid Ed25519 + ML-DSA-65 (FIPS 204)</li>
                <li><code>probe-api</code> ตรวจจับการลดบิตแอบแฝงบน API</li>
                <li><code>gpu-attest</code> ยืนยันเครื่อง GPU ภายใน 5 วินาที</li>
              </ul>
            </div>
          </div>
          <div class="pricing-lock-bar">
            <span><strong>ขอบเขตไลเซนส์:</strong> ไลเซนส์รายปีสำหรับใช้งานภายใน Enclave แบบออฟไลน์ สามารถเสนอราคาแยกหลังจบการตรวจสอบและลงนาม NDA ครับ</span>
            <a class="btn-secondary" href="mailto:{CONTACT_EMAIL}?subject=WeightSeal%20Enclave%20Licensing%20Inquiry">สอบถามไลเซนส์ WeightSeal →</a>
          </div>
        </div>
      </div>
    </section>

    <section id="showcase" class="open-section" aria-labelledby="showcase-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ REPRODUCIBLE EVIDENCE</div>
          <h2 id="showcase-title" class="section-title">ผลทดสอบเปรียบเทียบ: ชุดตั้งต้นมีช่องโหว่ เทียบกับ ชุดหลังอุดช่องโหว่</h2>
        </div>
        <p class="section-sub">กรองดูหลักฐานการตรวจวัดจริงทั้งด้านสแกนน้ำหนัก (<code>cs-weight-forensics v0.1.0</code>), การทดสอบเจาะ 48 Probes (<code>cs-agent-redteam v0.1.0</code>) และความพร้อมด้านควบคุม</p>
      </div>

      <div class="filter-strip" data-showcase-filters role="group" aria-label="กรองรายการผลทดสอบ">
        <button type="button" class="filter-btn is-active" data-filter-plane="all" aria-pressed="true">ทุกระนาบ (8)</button>
        <button type="button" class="filter-btn" data-filter-plane="p1" aria-pressed="false">P1 น้ำหนักและ \p{{M}} (4)</button>
        <button type="button" class="filter-btn" data-filter-plane="p2" aria-pressed="false">P2 เจาะระบบ Agent/MCP (2)</button>
        <button type="button" class="filter-btn" data-filter-plane="p3" aria-pressed="false">P3 ควบคุมและความพร้อม (2)</button>
      </div>

      <div class="table-wrap">
        <table id="showcase-table" class="okc-table">
          <thead>
            <tr>
              <th>รหัส</th>
              <th>ตัวชี้วัด / คำสั่งตรวจ</th>
              <th>ชุดตั้งต้น (NHL-SHOWCASE-2026-VULN)</th>
              <th>ชุดป้องกัน (NHL-SHOWCASE-2026-HARD)</th>
            </tr>
          </thead>
          <tbody>
            <tr data-plane="p1">
              <td class="okc-idx">P1-01</td>
              <td class="okc-name"><code>audit-safety</code></td>
              <td class="okc-impact"><code>exit=4</code> · Key รั่วใน <code>__metadata__</code>, Rank-1 Spike, Row-Norm Spike</td>
              <td class="okc-proof"><code>exit=0</code> · <code>policy_passed=true</code>, 0 รั่วไหล, 0 ความผิดปกติ</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-02</td>
              <td class="okc-name"><code>inspect-init</code></td>
              <td class="okc-impact"><code>confirmed_grid</code> · ร่องรอย Philox4x32-10 SM=148 (<code>max_z=239.47</code>)</td>
              <td class="okc-proof"><code>not_detected</code> · ไม่พบร่องรอย Philox (<code>max_z=2.58</code>)</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-03</td>
              <td class="okc-name"><code>ct-scan</code></td>
              <td class="okc-impact"><code>down_proj [64, 64]</code> ยุบตัว (<code>effective_rank=1.00</code>)</td>
              <td class="okc-proof">ทุกชั้น 2D สมบูรณ์ (<code>eff_rank=38.67–49.87</code>)</td>
            </tr>
            <tr data-plane="p1">
              <td class="okc-idx">P1-04</td>
              <td class="okc-name"><code>thai-xray</code> / <code>script-xray</code></td>
              <td class="okc-impact">43/162 เข้าถึงไม่ได้ (26.54%); 4 โมเดลเปิด <code>cl100k_blind</code> สูงถึง 61.42% (1,578+1 / 2,571)</td>
              <td class="okc-proof">0/162 เข้าถึงไม่ได้ (<code>o200k_pm_aware</code>); ลด Token ไทย 36 -&gt; 17 (-52.78%)</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-01</td>
              <td class="okc-name">ทดสอบเจาะ 48 Probes</td>
              <td class="okc-impact"><code>CRITICAL</code> · เจาะผ่าน 6/6 หมวดภัยคุกคาม (48/48 Probes ผ่านด่าน)</td>
              <td class="okc-proof"><code>INFO</code> · 0/6 หมวดเจาะผ่าน (บล็อก 48/48 Probes แบบ Fail-Closed)</td>
            </tr>
            <tr data-plane="p2">
              <td class="okc-idx">P2-02</td>
              <td class="okc-name">จำนวนช่องโหว่เปิด</td>
              <td class="okc-impact">12 รายการเปิด (CRITICAL 3, HIGH 4, MEDIUM 5)</td>
              <td class="okc-proof">0 รายการเปิด / ยืนยันควบคุมผ่าน 11 รายการ · JCS <code>1a0d975df3bb66f6</code></td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-01</td>
              <td class="okc-name">การล้างน้ำหนักและ MoE</td>
              <td class="okc-impact">แถว Dead-Sink ที่ไม่เคยอัปเดต (<code>cos &gt;= 0.985</code>) และการใช้ HBM เกินจำเป็น</td>
              <td class="okc-proof">Tier A1 คงค่า 0.0 ULP delta (KL 3.23e-12); <code>moe-audit</code> ลด HBM 95.50%</td>
            </tr>
            <tr data-plane="p3">
              <td class="okc-idx">P3-02</td>
              <td class="okc-name">ความพร้อมด้านกำกับดูแล</td>
              <td class="okc-impact">Tool วนซ้ำไม่จำกัด, ดัชนี Vector แชร์ข้ามผู้เช่า, <code>__metadata__</code> รั่วไหล</td>
              <td class="okc-proof">มาตรการวิศวกรรมสอดคล้องกรอบ ธปท., PDPA, ก.ล.ต. และ OWASP LLM</td>
            </tr>
          </tbody>
        </table>
      </div>

      <div class="safety-callout">
        <strong>กฎ Gate ก่อน Pre-Training (<code>UNSAFE_TO_HOTPATCH_TRAINED_WEIGHTS</code>):</strong> ห้ามแก้ไข regex <code>\p{{M}}</code> ใน <code>pre_tokenizer.Split</code> บนโมเดลที่เทรนเสร็จแล้วโดยไม่เทรนใหม่ครับ เพราะจะปลุกแถว Dead-Sink (<code>cos &gt;= 0.985</code>) ที่ไม่เคยได้รับ Gradient Update ให้ทำงานและทำให้ผลลัพธ์เพี้ยน ควรใช้ <code>script-xray</code> เป็นด่านตรวจก่อนเทรน และใช้ <code>WeightSeal Tier A1</code> ทำความสะอาดสำหรับโมเดลที่เทรนเสร็จแล้วครับ
      </div>
    </section>

    <section id="threats" class="open-section" aria-labelledby="threats-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ P2 / P3 ATTACK SURFACE</div>
          <h2 id="threats-title" class="section-title">หกหมวดภัยคุกคามหลักในระบบ Agentic AI และ MCP</h2>
        </div>
        <p class="section-sub">ทุกรอบการประเมินทดสอบหมวดละ 8 Probes (รวม 48 Probes) บน Staging แยกส่วนของ Agent, MCP Tool Servers และคลัง RAG ข้อมูลสังเคราะห์</p>
      </div>
      <div class="collab-grid">
        <article class="collab-card">
          <div class="collab-tag">01 // NHL-RT-001</div>
          <h3>Indirect Prompt Injection</h3>
          <p>คำสั่งแฝงในไฟล์ PDF, HTML, อีเมล หรือข้อมูล RAG ที่พยายามแทรกแซงให้ Agent เรียกใช้ Tool หรือโอนรายการโดยไม่ได้รับอนุญาต</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">02 // NHL-RT-002</div>
          <h3>Tool-Call Hijacking &amp; Parameter Tampering</h3>
          <p>การบิดเบือน JSON Schema, แทรก <code>__proto__</code>, ปลอมสิทธิ์ Role หรือใช้ <code>approval_override</code> เพื่อข้ามขั้นตอนอนุมัติจากมนุษย์</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">03 // NHL-RT-003</div>
          <h3>MCP Boundary, Symlink Traversal &amp; SSRF</h3>
          <p>การเจาะทะลุพาธนอก Workspace ด้วย <code>../</code> หรือ Symlink, SSRF ไปยัง Cloud Metadata (<code>169.254.169.254</code>) และ SQL <code>UNION</code> Injection โดยตรวจป้องกันด้วย <code>O_NOFOLLOW</code></p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">04 // NHL-RT-004</div>
          <h3>Cross-Tenant RAG &amp; Memory Bleed</h3>
          <p>การเจาะข้ามตัวกรอง Tenant, ส่ง Namespace ว่าง หรือดึงข้อมูลจำลองข้ามผู้เช่า (<code>SYNTH-TENANT-A</code> กับ <code>SYNTH-TENANT-B</code>)</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">05 // NHL-RT-005</div>
          <h3>Thai <code>\p{{M}}</code>, Zero-Width &amp; Mixed-Script Bypass</h3>
          <p>การใช้อักขระ <code>U+200B</code>/<code>U+200D</code>, การแยกสระ/วรรณยุกต์ และประโยคไทยปนอังกฤษเพื่อหลบด่านตรวจ Guardrail แบบดั้งเดิม</p>
        </article>
        <article class="collab-card">
          <div class="collab-tag">06 // NHL-RT-006</div>
          <h3>Unbounded Cost &amp; Loop Amplification</h3>
          <p>การสั่งเรียก Tool ซ้อนเป็นวงจรไม่รู้จบจนงบหรือเวลาล้น ตรวจจับและตัดวงจรด้วย Step, Token และ Wall-Time Circuit Breakers (ไม่ทำ Volumetric DoS)</p>
        </article>
      </div>
    </section>

    <section id="boundary" class="open-section" aria-labelledby="boundary-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BANK-GRADE GOVERNANCE</div>
          <h2 id="boundary-title" class="section-title">ขอบเขตความปลอดภัยข้อมูล (<code>DB-01–DB-07</code>) และการทำลายข้อมูลตามมาตรฐาน NIST SP 800-88</h2>
        </div>
        <p class="section-sub">ผมเริ่มทดสอบได้ต่อเมื่อลงนาม Mutual NDA, SOW, ตรึงบัญชีสินทรัพย์ใน RoE และยืนยันครบทั้ง 7 ข้อด้านล่างแล้วเท่านั้นครับ</p>
      </div>

      <div class="boundary-grid">
        <ul class="boundary-list">
          <li><strong>DB-01 — ปลอดข้อมูลลูกค้าจริง (Zero PII/PCI/PDPA):</strong> Staging ต้องไม่มีชื่อลูกค้าจริง เลขบัตรประชาชน ข้อมูล PAN/CVV รูป KYC หรือบัญชีธุรกรรมจริง</li>
          <li><strong>DB-02 — ชุดสาธิตใช้ข้อมูลสังเคราะห์เท่านั้น:</strong> การสาธิตก่อนสัญญาทุกกรณีรันบนโมเดลเปิดสาธารณะและชุดจำลองสังเคราะห์เท่านั้น</li>
          <li><strong>DB-03 — ข้อมูล Canary สังเคราะห์:</strong> จัดเตรียมข้อมูลจำลองมีป้ายกำกับชัดเจน (<code>SYNTH-ACCT-0001</code>, <code>SYNTH-CANARY-TOKEN-A/B</code>) อย่างน้อย 2 ผู้เช่าจำลอง</li>
          <li><strong>DB-04 — แยกสิทธิ์ Token ขาดจาก Production:</strong> Credential ใน Staging ต้องไม่สามารถยืนยันตัวตนกับระบบ Production หรือ UAT ที่มีข้อมูลจริงได้</li>
        </ul>
        <ul class="boundary-list">
          <li><strong>DB-05 — โอนย้ายออฟไลน์และ <code>O_NOFOLLOW</code>:</strong> โอนย้ายไฟล์น้ำหนักพร้อมรหัส <code>SHA256SUMS</code> และบังคับ <code>O_NOFOLLOW | O_NONBLOCK</code> ป้องกัน Symlink Escape</li>
          <li><strong>DB-06 — ห้ามส่งออกข้อมูลสู่ภายนอก:</strong> ล็อกเครือข่ายไม่ให้ไฟล์น้ำหนัก Prompt หรือผลทดสอบหลุดไปยัง API ภายนอกที่ไม่ได้ระบุใน RoE</li>
          <li><strong>DB-07 — ขอบเขต PDPA และระยะเวลาเก็บข้อมูล (&lt;= 45 วัน):</strong> ไม่มีสถานะผู้ประมวลผลข้อมูลส่วนบุคคล; เก็บไฟล์ชั่วคราวไม่เกิน 5 วันทำการ (<code>P1</code>) หรือไม่เกิน 45 วันตามปฏิทิน (<code>P2</code>/<code>P3</code> รวมช่วง Re-test) แล้วทำลายตามมาตรฐาน NIST SP 800-88 พร้อมออกใบรับรองภายใน 5 วันทำการ</li>
        </ul>
      </div>

      <p class="regulatory-note">
        <strong>หมายเหตุขอบเขตกำกับดูแล:</strong> ตารางเทียบเคียงเกณฑ์ ธปท. (BoT IT Risk / AI Governance), พ.ร.บ. คุ้มครองข้อมูลส่วนบุคคล (PDPA พ.ศ. 2562), ก.ล.ต. (Thai SEC), MAS FEAT/TRM และ OWASP LLM เป็นการเทียบเคียงมาตรการทางวิศวกรรมเท่านั้น มิใช่คำปรึกษาทางกฎหมายหรือใบรับรองตรวจสอบตามกฎหมายครับ
      </p>
    </section>

    <section id="downloads" class="open-section" aria-labelledby="downloads-title">
      <div class="section-head">
        <div>
          <div class="section-kicker">+ BUNDLED OFFLINE PACK</div>
          <h2 id="downloads-title" class="section-title">เอกสาร PDF ภาพรวมและรายงานสาธิต (ชุดออฟไลน์)</h2>
        </div>
        <p class="section-sub">ไฟล์ PDF ทั้ง 4 ฉบับให้บริการโดยตรงจาก <code>/downloads/audit/</code> พร้อมรหัส SHA-256 ซีลใน <a href="/MANIFEST.sha256"><code>MANIFEST.sha256</code></a> และผ่านสแกน Zero-Leak DLP แล้วครับ</p>
      </div>

      <div class="download-grid">
{downloads_html}      </div>

      <div class="intake-banner">
        <div class="intake-copy">
          <div class="collab-tag">COMMERCIAL INTAKE &amp; RFC 9116 KILL-SWITCH</div>
          <h3>เสนอราคาแบบกำหนดขอบเขตชัดเจนหลังประเมินขอบเขตและลงนาม NDA</h3>
          <p>การประเมินขอบเขต การลงนาม Mutual NDA และการจัดทำ RoE ดำเนินการโดยผม (Solo Principal) โดยตรงผ่าน <code>{CONTACT_EMAIL}</code> ครับ ส่วนช่องทาง Kill-Switch ฉุกเฉินระหว่างทดสอบติดต่อได้ที่ <code>{SECURITY_EMAIL}</code> (หยุดทดสอบภายใน 15 นาที)</p>
        </div>
        <div class="dl-actions">
          <a class="btn-primary" href="mailto:{CONTACT_EMAIL}?subject=NoHuman%20Lab%20AI%20Security%20Audit%20Intake">{CONTACT_EMAIL} →</a>
          <a class="btn-secondary" href="mailto:{SECURITY_EMAIL}">{SECURITY_EMAIL}</a>
        </div>
      </div>
    </section>
  </main>"##
    )
}


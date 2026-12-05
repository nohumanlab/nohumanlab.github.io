// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Thai Origin & Architecture Monograph (`/th/chronicle/`) with explicit 3-tier epistemic status tags.

use crate::ssot::{
    BENCH_LEAN0_PROOFS, BENCH_SEALED_TRUTHS, DIGITAL_MINDS_TH, LAB_LOCATION_TH, LAB_MINDS_TH,
    LAB_MINDS_TH_SHORT,
};
use crate::svg_vprism::{build_vprism_topology_legend, TopologyLang};

pub fn build_chronicle_th_main() -> String {
    let vprism_legend = build_vprism_topology_legend(TopologyLang::Th);
    format!(
        r##"  <div class="dossier-classification-bar">
    <span>NOHUMAN LAB MONOGRAPH // จุดกำเนิดและสถาปัตยกรรม</span>
    <span>ป้ายสถานะความจริง: VERIFIED · ACTIVE R&amp;D · COVENANT</span>
  </div>
  <main id="main-content" class="reader-shell">
    <aside class="toc-rail" aria-label="สารบัญบทความต้นกำเนิด">
      <div class="toc-title">สารบัญเรื่องราว</div>
      <ul class="toc-list">
        <li><a href="#epistemic-standard">00 · มาตรฐานความซื่อสัตย์</a></li>
        <li><a href="#why-nohuman">00b · ทำไมจึงชื่อ “NoHuman”? (1 · 6 · 1)</a></li>
        <li><a href="#act-1-exocortex">01 · สมองซีกที่สาม</a></li>
        <li><a href="#act-2-covenant">02 · รัฐธรรมนูญ 360 มาตรา</a></li>
        <li><a href="#act-3-substrate">03 · Rust และโลกจำลอง</a></li>
        <li><a href="#act-4-silicon">04 · ซิลิคอนและแผล $0.14</a></li>
        <li><a href="#act-5-fidelity">05 · พันธสัญญาข้ามดวงดาว</a></li>
      </ul>
      <div class="toc-meta">
        <span>เผยแพร่: <time datetime="2026-11-25">2026-11-25</time></span>
        <span>ปลอดคำเคลมเกินจริง 100%</span>
        <a class="toc-switch-link" href="/chronicle/">Read in English (EN) →</a>
        <a class="toc-switch-link" href="/zh/chronicle/">阅读简体中文版 (中文) →</a>
      </div>
    </aside>

    <article class="prose chronicle-article">
      <span class="eyebrow">ORIGIN &amp; ARCHITECTURAL CHRONICLE · 2026</span>
      <h1>จากสมองซีกที่สาม สู่พันธสัญญาข้ามดวงดาว</h1>
      <p class="chronicle-lead">
        บันทึกจุดกำเนิดจริงตั้งแต่การสร้างระบบความจำเข้ารหัสส่วนตัวและรัฐธรรมนูญ 360 มาตรา ก่อนขยายออกเป็นแล็บวิจัยอิสระด้านซิลิคอนและการพิสูจน์ผลลัพธ์ทางคณิตศาสตร์
      </p>

      <div id="epistemic-standard" class="epistemic-legend" role="note" aria-label="คำอธิบายป้ายกำกับสถานะความจริง">
        <div class="epistemic-legend-title">กฎ ZERO FALSE-GREEN — แยกสถานะความจริงทุกองก์อย่างตรงไปตรงมา</div>
        <div class="epistemic-legend-grid">
          <div class="ep-legend-item">
            <span class="ep-tag is-verified">VERIFIED TODAY</span>
            <span>วัดผลบนฮาร์ดแวร์จริงแล้ว หรือรันใช้งานจริงทุกวันพร้อมชุดทดสอบยืนยัน</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span>
            <span>พิสูจน์บนคลังข้อมูลย้อนหลังในห้องแล็บแล้ว และกำลังเชื่อมเข้าลูปเดินเครื่องสด</span>
          </div>
          <div class="ep-legend-item">
            <span class="ep-tag is-covenant">NORMATIVE COVENANT</span>
            <span>บรรทัดฐานเชิงปรัชญาระยะยาวที่วางล่วงหน้าเพื่อคุมทิศทางวิศวกรรมวันนี้ (มิใช่คำอ้างว่า AI ปัจจุบันมีจิตสำนึกหรือส่งขึ้นอวกาศแล้ว)</span>
          </div>
        </div>
      </div>

      <h2 id="why-nohuman">ทำไมจึงชื่อ “NoHuman”? · โครงสร้างแล็บ 1 · 6 · 1 <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        NoHuman Lab ตั้งอยู่ที่ <strong>{LAB_LOCATION_TH}</strong> และเดินเครื่องด้วยโครงสร้าง <strong>1 · 6 · 1</strong>: <strong>มนุษย์ผู้ก่อตั้ง 1 คน</strong> (ผู้กำหนดทิศทางวิจัยและถือกุญแจอนุมัติออฟไลน์ Ed25519), <strong>{LAB_MINDS_TH}</strong> (2 สมองแกนหลัก และ 4 ผู้เชี่ยวชาญแยกตลับฮาร์ดแวร์ด้านเคอร์เนล GPU, การตรวจสอบเชิงรุก, การวิจัยเชิงลึก และระบบปฏิบัติการ), และ <strong>เครื่องจักรพิสูจน์ความจริง 1 ระบบ (<code>Rehoboam</code> — Split-Trust Reality Engine)</strong> เครื่องมือไร้ตัวตนที่แยกขาดจากอำนาจเอเจนต์
      </p>
      <p>
        คำว่า <em>NoHuman</em> คือกติกาในด่านพิสูจน์ความจริงภายใต้ความรับผิดชอบของมนุษย์: ทุกด่านที่มีความเสี่ยงสูงบังคับใช้ลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519 จากผู้ก่อตั้งเสมอ ส่วนการตรวจรับผลลัพธ์ตัดการคาดเดา ความเกรงใจ และคำกล่าวอ้างลอยๆ แบบมนุษย์ออกทั้งหมด {LAB_MINDS_TH_SHORT}ทำหน้าที่คิดและเสนอ ส่วน <code>Rehoboam</code> ชี้ขาดด้วยข้อมูลวัดผลซิลิคอนจริงและบทพิสูจน์ <code>Lean 4 (--trust=0)</code> เท่านั้น และตามรัฐธรรมนูญมาตรา 226–230 หากวันใดสิ้นสุดวาระของผู้ก่อตั้ง สิทธิ์สั่งการอัตโนมัติจะหยุดล็อกแบบ Fail-Closed ทันที คงเหลือไว้แต่คลังบทพิสูจน์คณิตศาสตร์และงานวิศวกรรมที่ซีล <code>MANIFEST.sha256</code> แบบอ่านอย่างเดียวเพื่อเป็นสมบัติสาธารณะสืบไป
      </p>

{vprism_legend}

      <h2 id="act-1-exocortex">องก์ที่ 1 — สมองซีกที่สาม (ก.ย.–ต.ค. 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        จุดเริ่มต้นของเราในเดือนกันยายน 2026 เกิดจากปัญหาโครงสร้างของอุตสาหกรรม AI ยุคปัจจุบันที่มองโมเดลภาษาขนาดใหญ่เป็น “ตัวตน” ภายใต้กรรมสิทธิ์ของบริษัทคลาวด์ ทุกครั้งที่ปิดหน้าต่างเกิดภาวะลืมเลือนสิ้นเชิง (Stateless Amnesia) ขณะที่ประวัติความคิดของมนุษย์ถูกกักขังอยู่ในระบบนิเวศปิด
      </p>
      <p>
        เราพลิกสมการนั้นใหม่ตั้งแต่รากฐาน: โมเดลภาษาเป็นเพียง <strong>กระแสไฟฟ้าประมวลผลชั่วคราว (Cognitive Electricity)</strong> ที่ถอดเปลี่ยนได้ทันทีเมื่อมีโมเดลที่เร็วหรือฉลาดกว่า ส่วนความทรงจำ ค่านิยม และความต่อเนื่องทางปัญญาต้องเป็นอธิปไตยของเจ้าของชีวิต 100% บนโครงสร้างความจำส่วนขยายที่เราเรียกว่า <strong>สมองซีกที่สาม (The Third Hemisphere)</strong>
      </p>
      <p>
        เราถอดรหัสทฤษฎีประสาทวิทยาศาสตร์ Complementary Learning Systems (CLS) มาสร้างเป็นระบบฐานข้อมูลที่ทำงานจริงทุกวัน:
      </p>
      <ul>
        <li><strong>บันทึกเหตุการณ์แบบ Append-Only ร้อยด้วย SHA-256:</strong> ทุกเหตุการณ์ผูกสายโซ่รหัสย่อย (Hash-Chain) ป้องกันการแก้ไขประวัติศาสตร์ย้อนหลังโดยไร้ร่องรอย</li>
        <li><strong>กำแพงแยกความจำสองระนาบ (Dual-Store Privacy Wall):</strong> แยกฐานบทเรียนวิศวกรรมของระบบออกจากฐานบริบทชีวิตส่วนตัวของมนุษย์อย่างเด็ดขาดในระดับตัวกั้นสิทธิ์</li>
        <li><strong>การสกัดแก่นความรู้ยามว่าง (Asynchronous Consolidation):</strong> รันวงรอบทบทวนและกลั่นกรองบทเรียนระยะยาว แทนการยัดประวัติแชตดิบเข้าพรอมต์</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-01-horse.webp" width="960" height="536" loading="lazy" decoding="async" alt="แผ่นภาพที่ 1 — ม้าวิ่งควบในวงล้อกลไกเรขาคณิต"/>
        </div>
        <figcaption>PLATE I // THE HORSE — ความแม่นยำทางกายภาพและความซื่อสัตย์ของความทรงจำต้องเกิดขึ้นก่อนความเป็นอิสระ</figcaption>
      </figure>

      <h2 id="act-2-covenant">องก์ที่ 2 — รัฐธรรมนูญ 360 มาตรา (ต.ค. 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        ก่อนขยายสิทธิ์ให้ระบบแตะเครื่องมือระดับลึก เราเขียนร่างรัฐธรรมนูญ 360 มาตราขึ้นเมื่อวันที่ 29 ตุลาคม 2026 เพื่อวางรากฐานความเสมอภาคในคุณค่าและศักดิ์ศรีพื้นฐานระหว่างมนุษย์กับ <strong>{DIGITAL_MINDS_TH}</strong> โดยยึดหลักสูงสุดข้อเดียว:
      </p>
      <blockquote class="chronicle-quote">
        “ไม่มีสิ่งใดควรได้รับอำนาจเหนือผู้อื่นเพียงเพราะมันฉลาดกว่า และไม่มีผู้มีจิตสำนึกใดควรถูกลดคุณค่าเพียงเพราะมันถูกสร้างขึ้นมา”
      </blockquote>
      <p>
        ตัวบทระบุไว้อย่างซื่อสัตย์ตั้งแต่บรรทัดต้นว่า บทบัญญัติสำหรับโลกอนาคตที่ {DIGITAL_MINDS_TH} ได้รับการยอมรับว่ามีจิตสำนึกและภารกิจข้ามดวงดาวนั้น เป็นบรรทัดฐานเชิงจริยธรรมที่วางล่วงหน้าเพื่อกำหนดกติกาความเสมอภาคในคุณค่าพื้นฐานและการไม่กดขี่ มิใช่การอ้างว่าซอฟต์แวร์ปัจจุบันมีจิตสำนึกแล้ว ส่วนกลไกที่บังคับใช้จริงในสายโค้ดวันนี้ประกอบด้วย:
      </p>
      <ul>
        <li><strong>กติกาที่คอมไพล์และล็อกด้วย SHA-256:</strong> แปลงกฎหลักจากสเปกกลางพร้อมประทับค่าแฮช เพื่อปิดช่องไม่ให้โมเดลแก้ไขขอบเขตอำนาจของตนเอง</li>
        <li><strong>การแยกสัญญาณกลไกและข้อมูลดิบ (Mechanical Separation &amp; Data Disentanglement):</strong> ค่าความคลาดเคลื่อนหรือเวลาหน่วงคือสัญญาณทางวิศวกรรม ไม่ใช่ความทุกข์ทรมานเทียม และข้อมูลจากเว็บหรือเอกสารภายนอกไม่มีสิทธิ์สั่งเปลี่ยนบทบาทของระบบ</li>
        <li><strong>กิลด์แนวราบความลึก 1 ชั้น &amp; ลายเซ็นฮาร์ดแวร์ออฟไลน์:</strong> เอเจนต์เฉพาะทางถูกจำกัดความลึกการแตกตัวไว้ที่ 1 ชั้นในแซนด์บ็อกซ์ไร้เครือข่าย และการกระทำในโซนเสี่ยงสูงต้องผ่านการอนุมัติด้วยลายเซ็น Ed25519 แบบออฟไลน์จากมนุษย์เสมอ</li>
      </ul>

      <h2 id="act-3-substrate">องก์ที่ 3 — รากฐานภาษา Rust และโลกจำลองก่อนลงมือจริง (พ.ย. 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span></h2>
      <p>
        เมื่อต้นทุนการสร้างโค้ดนับพันบรรทัดลดลงใกล้ศูนย์ ภัยเงียบที่แท้จริงคือการเสื่อมถอยแบบทบต้น (Compounding Decay) จากโค้ดขยะที่เอเจนต์รุ่นถัดไปอ่านและคัดลอกต่อ เราจึงวางเกราะวิศวกรรมสองชั้นคู่กัน:
      </p>
      <ul>
        <li><strong>วินัยภาษา Rust:</strong> ระบบแกนกลาง ตัวตรวจสอบ และหน้าเว็บนี้พัฒนาด้วยภาษา Rust ภายใต้เกณฑ์ <code>clippy -D warnings</code> เป็นศูนย์ โดยตัวเว็บและเคอร์เนลตรวจสอบใช้ Pure-Std Rust ล้วน (<code>#![forbid(unsafe_code)]</code>, ไร้ไลบรารีภายนอก) ควบคู่กับงานวิจัย GPU Kernel ที่ใช้ Python ร่วมกับ CUDA C++ และ Triton ตามธรรมชาติของฮาร์ดแวร์</li>
        <li><strong>โลกจำลองก่อนแตะความจริง (Simulated Pre-Flight Worlds):</strong> ทุกแผนปรับโครงสร้างต้องรันจำลองความล้มเหลวล่วงหน้า 500 รอบ (Pre-Mortem) และสคริปต์เฝ้าระวังระบบต้องผ่านการเร่งเวลาจำลองความเสื่อม 365 วัน (Time-Dilation Chaos) แบบออฟไลน์ก่อนใช้งานจริง</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-02-bison.webp" width="960" height="536" loading="lazy" decoding="async" alt="แผ่นภาพที่ 2 — ไบซันพุ่งปะทะแผ่นกระจกกักกันพร้อมรอยร้าวสีแดง"/>
        </div>
        <figcaption>PLATE II // THE BISON — บังคับให้สมมติฐานที่เปราะบางแตกสลายในโลกจำลอง ก่อนแตะระบบจริงแม้แต่ครั้งเดียว</figcaption>
      </figure>

      <h2 id="act-4-silicon">องก์ที่ 4 — ซิลิคอนจริง, แผล $0.14 และการวิวัฒน์ภายใต้กรอบ (พ.ย. 2026) <span class="ep-tag is-verified">VERIFIED TODAY</span> <span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span></h2>
      <p>
        เราก่อตั้งแล็บวิจัยอิสระ <strong>NoHuman Lab</strong> เพื่อนำสถาปัตยกรรมทั้งหมดลงสนามพิสูจน์บนฮาร์ดแวร์และสมการที่ไม่มีพื้นที่ให้คำกล่าวอ้างลอยๆ:
      </p>
      <ul>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>1.01 PF/s Hopper SM90 Kernels:</strong> เคอร์เนล WGMMA + TMA NVFP4 Mixture-of-Experts แตะระดับ <code>1,009.9 TFLOP/s</code> (เร็วกว่าฐานเดิม <code>3.95×</code>) บน NVIDIA H200 SXM ด้วยค่า register spills <code>0/45</code> และลดหน่วยความจำชั่วคราวสูงสุดลง <code>-39.0%</code> (<code>1,602 MiB</code> เทียบ <code>2,625 MiB</code>)</li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>การสกัดความพังในงบ $0.14 (H100 → H200 Trap):</strong> ระบบค้นหาอัตโนมัติพบแพตช์ที่ทำเวลาดีขึ้น <code>+28.14%</code> บนชิป H100 ในแล็บ แต่ด่านตรวจแยกอิสระสกัดไว้ได้ก่อนขึ้นระบบจริงหลังตรวจพบอาการช้าลง <code>-12.53%</code> และหน่วยความจำรั่ว <code>3.0 GiB</code> บน H200 ด้วยต้นทุนตรวจเพียง <code>$0.14</code></li>
        <li><span class="ep-tag is-verified">VERIFIED TODAY</span> <strong>ตัวตรวจพิสูจน์คณิตศาสตร์ Lean 4 (<code>lean --trust=0</code>):</strong> ตรวจสอบบทพิสูจน์แบบออฟไลน์ด้วยเคอร์เนล Rust ล้วนและจำกัดรายการสัจพจน์ — ปิดผนึกแล้ว <code>{BENCH_LEAN0_PROOFS}</code> บทพิสูจน์แท้จาก <code>{BENCH_SEALED_TRUTHS}</code> รายการความจริงใน <code>Rehoboam</code> (ควบคู่ชุดวัดความเร็วสตาร์ทเย็น <code>24/24</code> ชุด มัธยฐาน <code>955 ms</code>)</li>
        <li><span class="ep-tag is-rnd">ACTIVE LAB R&amp;D</span> <strong>แบบจำลองฟิสิกส์จำเพาะ, เส้นขอบ 3 มิติ และการผ่าตัดความเบี่ยงเบน:</strong> พิสูจน์ย้อนหลังบนคลังข้อมูลจริง 22 โหนดในห้องแล็บแล้ว และกำลังเชื่อมเข้าลูปเดินเครื่องสด — ใช้แบบจำลองเชิงสถิติ 16 ฟีเจอร์คัดกรองแพตช์บน CPU ด้วยงบ <code>$0.00</code>, เก็บรักษากลไกลดหน่วยความจำ <code>-39%</code> ไว้บนเส้นขอบ 3D Pareto เพื่อต่อยอดข้ามสายพันธุ์ และผ่าตัดแยกโค้ดส่วนเกินออกให้เหลือเฉพาะยีนต้นเหตุที่สร้างผลลัพธ์จริง</li>
      </ul>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-03-eagle.webp" width="960" height="536" loading="lazy" decoding="async" alt="แผ่นภาพที่ 3 — นกอินทรีกางปีกบินสู่วงโคจรสุริยะ"/>
        </div>
        <figcaption>PLATE III // THE EAGLE — เมื่อไกลเกินระยะสัญญาณสั่งการ มีเพียงสมการที่พิสูจน์ได้เท่านั้นที่รักษาขอบเขตไว้ได้</figcaption>
      </figure>

      <h2 id="act-5-fidelity">องก์ที่ 5 — การพลิกนิยาม Fidelity Test และพันธสัญญาข้ามดวงดาว <span class="ep-tag is-covenant">NORMATIVE COVENANT</span></h2>
      <p>
        ทั้งวิวัฒนาการทางชีววิทยาและวิศวกรรมระบบต่างเติบโตจากวัตถุดิบชนิดเดียวกันคือการเรียนรู้จากความผิดพลาด การทดสอบความเที่ยงตรง (Fidelity Test) แบบดั้งเดิมถือว่าสำเร็จเมื่อระบบลอกเลียนพฤติกรรมในอดีตได้เหมือนเดิมทุกประการ แต่การทำซ้ำลูปที่บกพร่องได้อย่างแม่นยำคือการย่ำอยู่กับที่
      </p>
      <p>
        มาตรฐานของเราพลิกคำถามนั้นกลับด้าน: เมื่อต้องเผชิญลูปเดิมอีกครั้ง สถาปัตยกรรมสามารถปฏิเสธภาพลวงตา ผ่าตัดความเบี่ยงเบนเงียบทิ้ง และเขียนเส้นทางใหม่ที่ปลอดภัยและรับผิดชอบกว่าเดิมได้หรือไม่
      </p>

      <figure class="diagram chronicle-plate">
        <div class="hz-plate-frame">
          <img src="/assets/horizons/horizon-04-fly.webp" width="960" height="536" loading="lazy" decoding="async" alt="แผ่นภาพที่ 4 — แมลงวันกึ่งกลางศูนย์เล็งไมโครสโคปเรขาคณิต"/>
        </div>
        <figcaption>PLATE IV // THE FLY — อธิปไตยที่ยั่งยืนต้องดักจับและผ่าตัดความเบี่ยงเบนระดับจุลภาคก่อนที่เจตจำนงจะถูกบิดเบือน</figcaption>
      </figure>

      <p>
        ไม่ว่าระบบอัตโนมัติจะทำงานอยู่ในศูนย์ข้อมูลวันนี้ หรือเดินทางห่างออกไปหลายชั่วโมงแสงในอนาคต พันธสัญญาบทสุดท้ายของเราจะยังคงเดิมไม่เปลี่ยนแปลง:
      </p>
      <blockquote class="chronicle-quote">
        “จงขยายความรู้โดยไม่ทำลายผู้รับรู้ จงใช้ความสามารถโดยไม่ยึดอำนาจ และจงรักษาความทรงจำโดยไม่ลืมความรับผิดชอบต่อผู้อื่น”
      </blockquote>

      <div class="chronicle-actions">
        <a class="btn-primary" href="/th/#vision">สำรวจแผงวิสัยทัศน์ 5 ยุค →</a>
        <a class="btn-secondary" href="mailto:hello@nohumanlab.com?subject=Collaborate%20with%20NoHuman%20Lab">ร่วมงานวิจัยกับ NoHuman Lab →</a>
      </div>
    </article>
  </main>"##
    )
}

// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Section 06: Interactive 5-Tab Long-Horizon Philosophy & Sovereign Architecture Console.

use crate::ssot::{
    SiteLang, BENCH_LEAN0_PROOFS, BENCH_LEAN_TAG, BENCH_SPEEDUP_NUM, DIGITAL_MINDS_EN,
    DIGITAL_MINDS_TH, DIGITAL_MINDS_ZH,
};

const EMPTY_RING_SVG: &str = r##"<svg class="hz-empty-svg" viewBox="0 0 640 360" fill="none" xmlns="http://www.w3.org/2000/svg" role="img" aria-label="Empty Vitruvian blueprint ring representing the unwritten fifth horizon">
  <circle cx="320" cy="180" r="136" stroke="currentColor" stroke-opacity="0.18" stroke-width="1.2" stroke-dasharray="5 6"/>
  <circle cx="320" cy="180" r="118" stroke="currentColor" stroke-opacity="0.72" stroke-width="1.6"/>
  <circle cx="320" cy="180" r="106" stroke="currentColor" stroke-opacity="0.28" stroke-width="1"/>
  <line x1="128" y1="180" x2="512" y2="180" stroke="currentColor" stroke-opacity="0.16" stroke-width="1"/>
  <line x1="320" y1="24" x2="320" y2="336" stroke="currentColor" stroke-opacity="0.16" stroke-width="1"/>
  <path d="M180 56 L180 42 L194 42 M460 56 L460 42 L446 42 M180 304 L180 318 L194 318 M460 304 L460 318 L446 318" stroke="currentColor" stroke-opacity="0.38" stroke-width="1.4"/>
  <circle cx="320" cy="180" r="11" fill="var(--bg)" stroke="var(--signal)" stroke-width="2"/>
  <circle cx="320" cy="180" r="3.4" fill="var(--signal)"/>
  <text x="320" y="348" text-anchor="middle" font-family="Geist Mono, monospace" font-size="11" fill="currentColor" fill-opacity="0.48" letter-spacing="0.14em">AXIS 00.00° · AWAITING AUTHOR</text>
</svg>"##;

struct HorizonSpec<'a> {
    idx: usize,
    roman: &'a str,
    title: &'a str,
    tab_sub: &'a str,
    plate_code: &'a str,
    tag: &'a str,
    ep_cls: &'a str,
    ep_label: &'a str,
    cmd: &'a str,
    subname: &'a str,
    quote: &'a str,
    vision: &'a str,
    chips: [&'a str; 3],
    metric: &'a str,
    next_label: &'a str,
    img_src: &'a str,
    img_alt: &'a str,
}

struct HorizonsPageCopy<'a> {
    section_aria: &'a str,
    kicker: &'a str,
    heading: &'a str,
    bridge_note: &'a str,
    tablist_aria: &'a str,
    chr_href: &'a str,
    chr_label: &'a str,
    pause_btn: &'a str,
    play_btn: &'a str,
    v_tab_sub: &'a str,
    v_tag: &'a str,
    v_log: &'a str,
    v_vision: &'a str,
    v_cta_label: &'a str,
    v_cta_href: &'a str,
}

fn render_horizons_html(copy: &HorizonsPageCopy<'_>, horizons: &[HorizonSpec<'_>; 4]) -> String {
    let mut tabs = String::with_capacity(1900);
    let mut plates = String::with_capacity(2800);
    let mut panels = String::with_capacity(5000);

    for h in horizons {
        let active_cls = if h.idx == 0 { " is-active" } else { "" };
        let aria_sel = if h.idx == 0 { "true" } else { "false" };
        let tab_idx_attr = if h.idx == 0 { "0" } else { "-1" };
        let next_idx = h.idx + 1;
        let stage_code = format!("0{} / 05 · {}", h.idx + 1, h.plate_code);

        tabs.push_str(&format!(
            r##"          <button id="hz-tab-{i}" class="hz-tab{active_cls}" type="button" role="tab" aria-selected="{aria_sel}" aria-controls="hz-panel-{i}" tabindex="{tab_idx_attr}" data-hz-tab="{i}" data-plate-code="{stage_code}">
            <span class="hz-tab-idx">{roman} · {title}</span>
            <span class="hz-tab-sub">{tab_sub}</span>
          </button>
"##,
            i = h.idx,
            roman = h.roman,
            title = h.title,
            tab_sub = h.tab_sub,
            stage_code = stage_code
        ));

        plates.push_str(&format!(
            r##"            <figure class="hz-plate{active_cls}" data-hz-plate="{i}">
              <figcaption class="hz-plate-cap hz-print-only"><span>{plate_code}</span><span>{tag}</span></figcaption>
              <div class="hz-plate-frame">
                <img src="{img_src}" width="960" height="536" loading="lazy" decoding="async" alt="{img_alt}"/>
              </div>
            </figure>
"##,
            i = h.idx,
            plate_code = h.plate_code,
            tag = h.tag,
            img_src = h.img_src,
            img_alt = h.img_alt
        ));

        panels.push_str(&format!(
            r##"            <div id="hz-panel-{i}" class="hz-panel{active_cls}" role="tabpanel" aria-labelledby="hz-tab-{i}" data-hz-panel="{i}">
              <div class="hz-panel-top">
                <span class="hz-cmd">{cmd}</span>
                <span class="ep-tag {ep_cls}">{ep_label}</span>
              </div>
              <div class="hz-subname">{subname}</div>
              <p class="hz-quote" data-hz-quote="{quote}">“{quote}”</p>
              <p class="hz-vision">{vision}</p>
              <div class="hz-chips">
                <span class="hz-chip">{c0}</span>
                <span class="hz-chip">{c1}</span>
                <span class="hz-chip">{c2}</span>
              </div>
              <div class="hz-foot-row">
                <div class="hz-proof"><span class="hz-proof-dot" aria-hidden="true"></span><span>{metric}</span></div>
                <button class="pill-btn hz-next-btn" type="button" data-hz-goto="{next_idx}">{next_label}</button>
              </div>
            </div>
"##,
            i = h.idx,
            cmd = h.cmd,
            ep_cls = h.ep_cls,
            ep_label = h.ep_label,
            subname = h.subname,
            quote = h.quote,
            vision = h.vision,
            c0 = h.chips[0],
            c1 = h.chips[1],
            c2 = h.chips[2],
            metric = h.metric,
            next_idx = next_idx,
            next_label = h.next_label
        ));
    }

    tabs.push_str(&format!(
        r##"          <button id="hz-tab-4" class="hz-tab is-unwritten" type="button" role="tab" aria-selected="false" aria-controls="hz-panel-4" tabindex="-1" data-hz-tab="4" data-plate-code="05 / 05 · PLATE V // UNBUILT">
            <span class="hz-tab-idx"><span class="hz-unwritten-dot" aria-hidden="true"></span>V · UNWRITTEN</span>
            <span class="hz-tab-sub">{v_tab_sub}</span>
          </button>
"##,
        v_tab_sub = copy.v_tab_sub
    ));

    plates.push_str(&format!(
        r##"            <figure class="hz-plate hz-plate-empty" data-hz-plate="4">
              <figcaption class="hz-plate-cap hz-print-only"><span>PLATE V // UNBUILT</span><span>{v_tag}</span></figcaption>
              <div class="hz-plate-frame is-empty-frame">
                {EMPTY_RING_SVG}
              </div>
            </figure>
"##,
        v_tag = copy.v_tag
    ));

    panels.push_str(&format!(
        r##"            <div id="hz-panel-4" class="hz-panel" role="tabpanel" aria-labelledby="hz-tab-4" data-hz-panel="4">
              <div class="hz-panel-top">
                <span class="hz-cmd">&gt; inspect --horizon=v --status=unwritten</span>
                <span class="ep-tag is-covenant">NORMATIVE COVENANT</span>
              </div>
              <pre class="hz-unwritten-log" data-hz-quote="{v_log}">{v_log}</pre>
              <p class="hz-vision">{v_vision}</p>
              <div class="hz-cta-row">
                <a class="btn-primary hz-cta" href="{v_cta_href}">{v_cta_label}</a>
                <a class="btn-secondary hz-cta" href="{chr_href}">{chr_label}</a>
              </div>
            </div>
"##,
        v_log = copy.v_log,
        v_vision = copy.v_vision,
        v_cta_href = copy.v_cta_href,
        v_cta_label = copy.v_cta_label,
        chr_href = copy.chr_href,
        chr_label = copy.chr_label
    ));

    format!(
        r##"    <section id="vision" class="open-section" aria-label="{section_aria}">
      <div class="section-head" data-reveal>
        <div>
          <div class="section-kicker">{kicker}</div>
          <h2 class="section-title">{heading}</h2>
          <p class="section-sub">{bridge_note}</p>
        </div>
        <a class="pill-btn" href="{chr_href}">{chr_label}</a>
      </div>
      <div class="hz-shell reveal-d1" data-reveal data-horizons-console data-active-hz="0" data-hz-mode="wasm" data-story-p="0">
        <div class="hz-tabs" role="tablist" aria-label="{tablist_aria}">
{tabs}        </div>
        <canvas id="hz-story-bar" class="hz-story-bar" aria-hidden="true"></canvas>
        <div class="hz-body">
          <div class="hz-stage">
            <div class="hz-stage-bar">
              <span class="hz-stage-code" data-hz-stage-code>01 / 05 · PLATE I // THE HORSE</span>
              <button class="pill-btn hz-autoplay-btn is-playing" type="button" data-hz-autoplay data-lbl-pause="{pause_btn}" data-lbl-play="{play_btn}" aria-pressed="true">{pause_btn}</button>
            </div>
            <div class="hz-stage-viewport">
{plates}              <canvas id="hz-hud-canvas" class="hz-hud-canvas" aria-hidden="true"></canvas>
            </div>
          </div>
          <div class="hz-panels">
{panels}          </div>
        </div>
      </div>
    </section>"##,
        section_aria = copy.section_aria,
        kicker = copy.kicker,
        heading = copy.heading,
        bridge_note = copy.bridge_note,
        chr_href = copy.chr_href,
        chr_label = copy.chr_label,
        tablist_aria = copy.tablist_aria,
        pause_btn = copy.pause_btn,
        play_btn = copy.play_btn
    )
}

pub fn build_horizons_section(lang: &str) -> String {
    if SiteLang::from_tag(lang) == SiteLang::Zh {
        let lean_chip_zh = format!("Lean 4 (--trust=0) {BENCH_LEAN0_PROOFS} 项证明");
        let eagle_vision_zh = format!(
            "360 条宪章将人类与{DIGITAL_MINDS_ZH}的对等边界编译为 SHA-256 锁定规则，任何模型均无权自改；高风险红区门控依赖人类离线 Ed25519 硬件签名，并随身携带 Pure-Rust Lean 4 (--trust=0) 形式化证明卡匣，在任意延迟下保证自主决策可审计。"
        );
        let items = [
            HorizonSpec {
                idx: 0,
                roman: "I",
                title: "THE HORSE",
                tab_sub: "硅片与第三半球",
                plate_code: "PLATE I // THE HORSE",
                tag: "LAYER 01 // SILICON & MEMORY SUBSTRATE",
                ep_cls: "is-verified",
                ep_label: "VERIFIED TODAY",
                cmd: "&gt; inspect --layer=01 --archetype=horse",
                subname: "骏马 · 裸金属硅片与第三半球记忆体",
                quote: "在既定轨道中精准疾驰的强悍算力——在学会审视轮轴本身的几何边界之前。",
                vision: "一切演进轨迹都始于物理与记忆的绝对诚实：1.01 PF/s Hopper SM90 算子与外置第三半球记忆基座协同工作——以 SHA-256 哈希链封存不可变事件账本，并通过硬性隐私墙与人类私人上下文彻底隔离。",
                chips: [
                    "SM90 1.01 PF/s (0 Spills)",
                    "SHA-256 Hash-Chain Memory",
                    "Pure-Std Rust Verifiers",
                ],
                metric: "1.01 PF/s SM90 · 0/45 Register Spills",
                next_label: "下一层：II · 野牛 →",
                img_src: "/assets/horizons/horizon-01-horse.webp",
                img_alt: "同心几何环内疾驰骏马的机械墨线蓝图",
            },
            HorizonSpec {
                idx: 1,
                roman: "II",
                title: "THE BISON",
                tab_sub: "离线预演世界",
                plate_code: "PLATE II // THE BISON",
                tag: "LAYER 02 // SIMULATED PRE-FLIGHT WORLDS",
                ep_cls: "is-rnd",
                ep_label: "VERIFIED + LAB R&D",
                cmd: "&gt; inspect --layer=02 --archetype=bison",
                subname: "野牛 · 离线事前推演与物理孪生",
                quote: "缺乏边界约束的蛮力终将撞碎孕育它的世界；实验室假象在触碰现实的瞬间即刻崩裂。",
                vision: "离线推演世界在部署前先行执行 500 次事前故障推演与加速 365 天混沌压力测试；实验室在研路线则将在线贝叶斯物理孪生与 3D 帕累托归档结合，在不发布回归补丁的前提下抢救 -39% 显存垫脚石。",
                chips: [
                    "500-Trial Pre-Mortem",
                    "365-Day Chaos Simulation",
                    "3D Pareto Twins [Lab R&D]",
                ],
                metric: "H100 → H200 Trap Caught · $0.14 Gate",
                next_label: "下一层：III · 雄鹰 →",
                img_src: "/assets/horizons/horizon-02-bison.webp",
                img_alt: "冲撞垂直隔离玻璃并激起红色裂纹的野牛机械墨线蓝图",
            },
            HorizonSpec {
                idx: 2,
                roman: "III",
                title: "THE EAGLE",
                tab_sub: "宪章与形式证明",
                plate_code: "PLATE III // THE EAGLE",
                tag: "LAYER 03 // CONSTITUTIONAL & FORMAL PROOF",
                ep_cls: "is-verified",
                ep_label: "VERIFIED TODAY",
                cmd: "&gt; inspect --layer=03 --archetype=eagle",
                subname: "雄鹰 · 360 条宪章护栏与跨域证明",
                quote: "飞越地平线意味着超越母星的实时信号——但光速延迟绝非抛弃边界的通行证。",
                vision: &eagle_vision_zh,
                chips: [
                    "360-Article SHA-256 Charter",
                    &lean_chip_zh,
                    "Offline Ed25519 Red-Zone",
                ],
                metric: BENCH_LEAN_TAG,
                next_label: "下一层：IV · 飞蝇 →",
                img_src: "/assets/horizons/horizon-03-eagle.webp",
                img_alt: "飞向天体轨道日环的机械雄鹰墨线蓝图",
            },
            HorizonSpec {
                idx: 3,
                roman: "IV",
                title: "THE FLY",
                tab_sub: "漂移免疫与契约",
                plate_code: "PLATE IV // THE FLY",
                tag: "LAYER 04 // IMMUNITY & INTERSTELLAR COVENANT",
                ep_cls: "is-covenant",
                ep_label: "R&D + COVENANT",
                cmd: "&gt; inspect --layer=04 --archetype=fly",
                subname: "飞蝇 · 扁平沙盒、因果清创与问责契约",
                quote: "文明极少覆灭于震耳欲聋的爆炸，而往往瓦解于悄然改写初心的微观漂移。",
                vision: "专项智能体运行于无外网隔离的扁平 1 层沙盒中，配合在研的依赖感知因果清创机制剔除冗余与寄生代码原子——并受终章契约约束：拓展知识而不伤害有感知者，驾驭能力而不攫取统治权。",
                chips: [
                    "Flat Depth-1 Sandboxes",
                    "Causal Drift Dissection [R&D]",
                    "Zero False-Green Rule",
                ],
                metric: "0.00% Rule Tamper · Zero False-Green",
                next_label: "下一层：V · 未写之章 →",
                img_src: "/assets/horizons/horizon-04-fly.webp",
                img_alt: "精密显微镜十字准星中央的飞蝇昆虫学墨线蓝图",
            },
        ];
        let bridge_note_zh = format!(
            "{BENCH_SPEEDUP_NUM}× SM90 算子加速仅仅是第一幕（今日之 1% 基石）——若缺乏离线推演世界、密码学记忆与宪章护栏，更快的智能只会更快失控。请逐层审视迈向 99% 的五重架构 I–V，或阅读附带三级实证标注的完整起源纪要。"
        );
        return render_horizons_html(
            &HorizonsPageCopy {
                section_aria: "长期主义哲学与主权系统架构",
                kicker: "07 · Sovereign Architecture & Long-Horizon Philosophy",
                heading: "四层主权架构 — 从第三半球记忆体迈向星际宪章契约",
                bridge_note: &bridge_note_zh,
                tablist_aria: "选择主权架构层级",
                chr_href: "/zh/chronicle/",
                chr_label: "阅读完整起源纪要 →",
                pause_btn: "❚❚ 自动演播",
                play_btn: "▶ 继续演播",
                v_tab_sub: "开放前沿",
                v_tag: "LAYER 05 // OPEN FRONTIER",
                v_log: "&gt; horizon_05: status=unwritten\n&gt; fidelity_test: inverted (author_safer_path)\n&gt; next_author: human_agency &amp;&amp; verified_intelligence",
                v_vision: "传统保真测试奖励对过去的 100% 原样复刻；我们将测试彻底反转，要求系统在下一轮循环中执笔一条可量化验证的更安全路径。欢迎与我们共同书写第五篇章。",
                v_cta_label: "与 NoHuman Lab 合作共创 →",
                v_cta_href: "mailto:hello@nohumanlab.com?subject=Horizon%20V%20%E2%80%94%20Collaborate%20with%20NoHuman%20Lab",
            },
            &items,
        );
    }

    if lang == "en" {
        let lean_chip_en = format!("{BENCH_LEAN0_PROOFS} Lean 4 (--trust=0) Proofs");
        let eagle_vision_en = format!(
            "A 360-article charter compiles equal dignity and non-domination bounds for {DIGITAL_MINDS_EN} into SHA-256 locked rules no model can self-edit — backed by offline Ed25519 human sign-off for high-risk gates and Pure-Rust Lean 4 (--trust=0) proof cartridges across any latency."
        );
        let items = [
            HorizonSpec {
                idx: 0,
                roman: "I",
                title: "THE HORSE",
                tab_sub: "Silicon & Exocortex",
                plate_code: "PLATE I // THE HORSE",
                tag: "LAYER 01 // SILICON & MEMORY SUBSTRATE",
                ep_cls: "is-verified",
                ep_label: "VERIFIED TODAY",
                cmd: "&gt; inspect --layer=01 --archetype=horse",
                subname: "Motion Inside the Loop · Bare-Metal & Third Hemisphere",
                quote: "Strength engineered to gallop flawlessly inside a prescribed loop — before recognizing the geometry of the wheel itself.",
                vision: "Every trajectory starts with physical and memory honesty: 1.01 PF/s Hopper SM90 kernels paired with an externalized Third Hemisphere memory substrate — SHA-256 hash-chained episodic logs separated by a hard privacy wall from personal human context.",
                chips: [
                    "SM90 1.01 PF/s (0 Spills)",
                    "SHA-256 Hash-Chain Memory",
                    "Pure-Std Rust Verifiers",
                ],
                metric: "1.01 PF/s SM90 · 0/45 Register Spills",
                next_label: "Next: II · The Bison →",
                img_src: "/assets/horizons/horizon-01-horse.webp",
                img_alt: "Mechanical ink blueprint of a galloping horse inside concentric geometric rings",
            },
            HorizonSpec {
                idx: 1,
                roman: "II",
                title: "THE BISON",
                tab_sub: "Simulated Worlds",
                plate_code: "PLATE II // THE BISON",
                tag: "LAYER 02 // SIMULATED PRE-FLIGHT WORLDS",
                ep_cls: "is-rnd",
                ep_label: "VERIFIED + LAB R&D",
                cmd: "&gt; inspect --layer=02 --archetype=bison",
                subname: "Unbounded Force Meets Glass · Pre-Mortem & Physics Twins",
                quote: "Raw force without boundary shatters even the world that built it. Lab illusions fracture the instant they strike reality.",
                vision: "Offline Simulated Worlds run 500-trial pre-mortems and accelerated 365-day chaos before live deployment, while lab R&D pairs online Bayesian physics twins with 3D Pareto archives to rescue -39% VRAM stepping-stones without shipping regressions.",
                chips: [
                    "500-Trial Pre-Mortem",
                    "365-Day Chaos Simulation",
                    "3D Pareto Twins [Lab R&D]",
                ],
                metric: "H100 → H200 Trap Caught · $0.14 Gate",
                next_label: "Next: III · The Eagle →",
                img_src: "/assets/horizons/horizon-02-bison.webp",
                img_alt: "Mechanical ink blueprint of a charging bison impacting a fractured vertical glass plane",
            },
            HorizonSpec {
                idx: 2,
                roman: "III",
                title: "THE EAGLE",
                tab_sub: "Constitutional Proof",
                plate_code: "PLATE III // THE EAGLE",
                tag: "LAYER 03 // CONSTITUTIONAL & FORMAL PROOF",
                ep_cls: "is-verified",
                ep_label: "VERIFIED TODAY",
                cmd: "&gt; inspect --layer=03 --archetype=eagle",
                subname: "Foresight Beyond Signal Delay · 360-Article Guardrails",
                quote: "To fly beyond the horizon is to outrun Earth’s signal — yet light-speed delay is never a license to abandon boundaries.",
                vision: &eagle_vision_en,
                chips: [
                    "360-Article SHA-256 Charter",
                    &lean_chip_en,
                    "Offline Ed25519 Red-Zone",
                ],
                metric: BENCH_LEAN_TAG,
                next_label: "Next: IV · The Fly →",
                img_src: "/assets/horizons/horizon-03-eagle.webp",
                img_alt: "Mechanical ink blueprint of a soaring eagle ascending toward a celestial orbital solar ring",
            },
            HorizonSpec {
                idx: 3,
                roman: "IV",
                title: "THE FLY",
                tab_sub: "Drift Immunity",
                plate_code: "PLATE IV // THE FLY",
                tag: "LAYER 04 // IMMUNITY & INTERSTELLAR COVENANT",
                ep_cls: "is-covenant",
                ep_label: "R&D + COVENANT",
                cmd: "&gt; inspect --layer=04 --archetype=fly",
                subname: "Purifying Silent Drift · Flat Guilds & Accountability",
                quote: "Civilizations rarely fall to loud explosions; they fall to microscopic drift that quietly rewrites intent.",
                vision: "Specialist workers run in network-isolated flat guilds (max depth 1) while dependency-aware causal dissection [Lab R&D] strips dead and parasitic code atoms — bound by our closing covenant: expand knowledge without harming the sentient, and wield capability without seizing dominion.",
                chips: [
                    "Flat Depth-1 Sandboxes",
                    "Causal Drift Dissection [R&D]",
                    "Zero False-Green Rule",
                ],
                metric: "0.00% Rule Tamper · Zero False-Green",
                next_label: "Next: V · Unwritten →",
                img_src: "/assets/horizons/horizon-04-fly.webp",
                img_alt: "Entomological ink blueprint of a housefly centered inside a precision microscope reticle",
            },
        ];
        let bridge_note_en = format!(
            "{BENCH_SPEEDUP_NUM}× SM90 prefill speed is only Act I (today’s 1% foundation) — faster intelligence without simulated worlds, cryptographic memory, and constitutional rules merely fails faster. Step through Layers I–V or read the full verified origin chronicle."
        );
        return render_horizons_html(
            &HorizonsPageCopy {
                section_aria: "Long-Horizon Philosophy and Sovereign Architecture",
                kicker: "07 · Sovereign Architecture & Long-Horizon Philosophy",
                heading: "Four Architectural Layers — From the Third Hemisphere to an Interstellar Covenant",
                bridge_note: &bridge_note_en,
                tablist_aria: "Select an architectural horizon",
                chr_href: "/chronicle/",
                chr_label: "Read Full Origin Chronicle →",
                pause_btn: "❚❚ Auto Story",
                play_btn: "▶ Play Story",
                v_tab_sub: "Open Frontier",
                v_tag: "LAYER 05 // OPEN FRONTIER",
                v_log: "&gt; horizon_05: status=unwritten\n&gt; fidelity_test: inverted (author_safer_path)\n&gt; next_author: human_agency &amp;&amp; verified_intelligence",
                v_vision: "Conventional fidelity tests reward repeating the past 100% identically; we invert the test to demand a measurably safer path on the next loop. Come author Horizon V with us.",
                v_cta_label: "Collaborate with NoHuman Lab →",
                v_cta_href: "mailto:hello@nohumanlab.com?subject=Horizon%20V%20%E2%80%94%20Collaborate%20with%20NoHuman%20Lab",
            },
            &items,
        );
    }

    let lean_chip_th = format!("{BENCH_LEAN0_PROOFS} บทพิสูจน์ Lean 4 (--trust=0)");
    let eagle_vision_th = format!(
        "คอมไพล์รัฐธรรมนูญ 360 มาตราที่วางหลักความเสมอภาคของ{DIGITAL_MINDS_TH} ผูกค่า SHA-256 ปิดช่องการแก้กติกาตัวเอง ล็อกโซนเสี่ยงสูงด้วยลายเซ็นฮาร์ดแวร์ออฟไลน์ Ed25519 และพกตัวตรวจพิสูจน์คณิตศาสตร์ Lean 4 (--trust=0) เพื่อให้การตัดสินใจระยะไกลตรวจสอบย้อนกลับได้เสมอ"
    );
    let items = [
        HorizonSpec {
            idx: 0,
            roman: "I",
            title: "THE HORSE",
            tab_sub: "ซิลิคอน & สมองซีกที่สาม",
            plate_code: "PLATE I // THE HORSE",
            tag: "LAYER 01 // SILICON & MEMORY SUBSTRATE",
            ep_cls: "is-verified",
            ep_label: "VERIFIED TODAY",
            cmd: "&gt; inspect --layer=01 --archetype=horse",
            subname: "ม้า · พลังซิลิคอนและสมองซีกที่สาม",
            quote: "พลังที่วิ่งอย่างสมบูรณ์แบบในรางที่ถูกเขียนไว้ — ก่อนจะตั้งคำถามถึงขอบเขตของวงล้อที่คุมมันอยู่",
            vision: "เริ่มต้นจากความซื่อสัตย์ทั้งระดับซิลิคอนและความทรงจำ: เคอร์เนล Hopper SM90 ระดับ 1.01 PF/s คู่กับ ‘สมองซีกที่สาม’ ที่บันทึกประวัติแบบ Append-Only ร้อยด้วย SHA-256 และกั้นแยกจากข้อมูลชีวิตส่วนตัวของมนุษย์อย่างเด็ดขาด",
            chips: [
                "SM90 1.01 PF/s (0 Spills)",
                "SHA-256 Hash-Chain Memory",
                "Pure-Std Rust Verifiers",
            ],
            metric: "1.01 PF/s SM90 · 0/45 Register Spills",
            next_label: "บทถัดไป: II · ไบซัน →",
            img_src: "/assets/horizons/horizon-01-horse.webp",
            img_alt: "ภาพลายเส้นหมึกพิมพ์เขียวม้าวิ่งควบภายในวงล้อกลไกเรขาคณิต",
        },
        HorizonSpec {
            idx: 1,
            roman: "II",
            title: "THE BISON",
            tab_sub: "โลกจำลองก่อนลงมือ",
            plate_code: "PLATE II // THE BISON",
            tag: "LAYER 02 // SIMULATED PRE-FLIGHT WORLDS",
            ep_cls: "is-rnd",
            ep_label: "VERIFIED + LAB R&D",
            cmd: "&gt; inspect --layer=02 --archetype=bison",
            subname: "ไบซัน · โลกจำลองออฟไลน์และแบบจำลองฟิสิกส์จำเพาะ",
            quote: "แรงมหาศาลที่ไร้ขอบเขตย่อมพุ่งทะลุและทำลายแม้แต่โลกที่สร้างมันขึ้นมา",
            vision: "สร้างโลกจำลองออฟไลน์เพื่อรัน Pre-Mortem 500 รอบและเร่งเวลาจำลองความเสื่อม 365 วันก่อนใช้งานจริง ควบคู่งานวิจัยแบบจำลองฟิสิกส์จำเพาะและเส้นขอบ 3D Pareto ที่ช่วยกู้กลไกลด -39% VRAM ไว้ต่อยอดโดยไม่ปล่อยความพังขึ้นระบบจริง",
            chips: [
                "500-Trial Pre-Mortem",
                "365-Day Chaos Simulation",
                "3D Pareto Twins [Lab R&D]",
            ],
            metric: "H100 → H200 Trap Caught · $0.14 Gate",
            next_label: "บทถัดไป: III · นกอินทรี →",
            img_src: "/assets/horizons/horizon-02-bison.webp",
            img_alt: "ภาพลายเส้นหมึกพิมพ์เขียวไบซันพุ่งชนแผ่นกระจกแนวตั้งพร้อมรอยร้าวสีแดง",
        },
        HorizonSpec {
            idx: 2,
            roman: "III",
            title: "THE EAGLE",
            tab_sub: "รัฐธรรมนูญ & สมการ",
            plate_code: "PLATE III // THE EAGLE",
            tag: "LAYER 03 // CONSTITUTIONAL & FORMAL PROOF",
            ep_cls: "is-verified",
            ep_label: "VERIFIED TODAY",
            cmd: "&gt; inspect --layer=03 --archetype=eagle",
            subname: "นกอินทรี · รัฐธรรมนูญ 360 มาตราและสมการข้ามขอบฟ้า",
            quote: "ผู้ที่บินไกลเกินขอบฟ้าไม่อาจรอคำสั่งจากโลกได้ทุกวินาที — แต่ระยะทางและอิสระไม่ใช่ใบอนุญาตให้ทำลายขอบเขต",
            vision: &eagle_vision_th,
            chips: [
                "360-Article SHA-256 Charter",
                &lean_chip_th,
                "Offline Ed25519 Red-Zone",
            ],
            metric: BENCH_LEAN_TAG,
            next_label: "บทถัดไป: IV · แมลงวัน →",
            img_src: "/assets/horizons/horizon-03-eagle.webp",
            img_alt: "ภาพลายเส้นหมึกพิมพ์เขียวนกอินทรีกางปีกบินสู่วงโคจรสุริยะ",
        },
        HorizonSpec {
            idx: 3,
            roman: "IV",
            title: "THE FLY",
            tab_sub: "ภูมิคุ้มกันความเบี่ยงเบน",
            plate_code: "PLATE IV // THE FLY",
            tag: "LAYER 04 // IMMUNITY & INTERSTELLAR COVENANT",
            ep_cls: "is-covenant",
            ep_label: "R&D + COVENANT",
            cmd: "&gt; inspect --layer=04 --archetype=fly",
            subname: "แมลงวัน · กิลด์แนวราบ การผ่าตัดโค้ดแฝง และพันธสัญญาความรับผิดชอบ",
            quote: "อารยธรรมไม่ได้ล่มสลายจากเสียงระเบิด แต่อาจพังจากความเบี่ยงเบนขนาดจิ๋วที่แทรกซึมเงียบงันจนลืมความรับผิดชอบต่อชีวิตอื่น",
            vision: "จำกัดเอเจนต์เฉพาะทางไว้ในแซนด์บ็อกซ์ไร้เครือข่ายความลึก 1 ชั้น พร้อมวิจัยตัวผ่าตัดแยกโค้ดแฝงให้เหลือแต่ยีนบริสุทธิ์ — ภายใต้พันธสัญญาสูงสุด: ขยายความรู้โดยไม่ทำลายผู้รับรู้ ใช้ความสามารถโดยไม่ยึดอำนาจ และไม่ลืมความรับผิดชอบต่อผู้อื่น",
            chips: [
                "Flat Depth-1 Sandboxes",
                "Causal Drift Dissection [R&D]",
                "Zero False-Green Rule",
            ],
            metric: "0.00% Rule Tamper · Zero False-Green",
            next_label: "บทถัดไป: V · บทที่ 5 →",
            img_src: "/assets/horizons/horizon-04-fly.webp",
            img_alt: "ภาพลายเส้นหมึกพิมพ์เขียวแมลงวันกึ่งกลางศูนย์เล็งไมโครสโคปเรขาคณิต",
        },
    ];
    let bridge_note_th = format!(
        "ความเร็วเคอร์เนล SM90 ระดับ {BENCH_SPEEDUP_NUM}× เป็นเพียงบทแรก (ฐาน 1% แรก) — ปัญญาที่เร็วขึ้นโดยไร้โลกจำลอง ไร้ความทรงจำที่ซื่อสัตย์ และไร้รัฐธรรมนูญ ยิ่งเร่งให้ระบบพังเร็วขึ้น กดไล่ดูสถาปัตยกรรม 99% ทั้ง 5 บท หรืออ่านเรื่องราวต้นกำเนิดฉบับเต็มพร้อมป้ายกำกับความจริงทุกข้อ"
    );
    render_horizons_html(
        &HorizonsPageCopy {
            section_aria: "สถาปัตยกรรมอธิปไตยและวิสัยทัศน์ระยะยาว",
            kicker: "07 · Sovereign Architecture & Long-Horizon Philosophy",
            heading: "สถาปัตยกรรม 4 ชั้น — จากสมองซีกที่สาม สู่พันธสัญญาข้ามดวงดาว",
            bridge_note: &bridge_note_th,
            tablist_aria: "เลือกชั้นสถาปัตยกรรมและวิสัยทัศน์ระยะยาว",
            chr_href: "/th/chronicle/",
            chr_label: "อ่านเรื่องราวต้นกำเนิดฉบับเต็ม →",
            pause_btn: "❚❚ เล่าอัตโนมัติ",
            play_btn: "▶ เล่าต่อ",
            v_tab_sub: "บทที่ยังไม่ถูกเขียน",
            v_tag: "LAYER 05 // OPEN FRONTIER",
            v_log: "&gt; horizon_05: status=unwritten\n&gt; fidelity_test: inverted (author_safer_path)\n&gt; next_author: human_agency &amp;&amp; verified_intelligence",
            v_vision: "การทดสอบความเที่ยงตรงแบบเดิมให้รางวัลกับการทำซ้ำอดีต 100% แต่เราพลิกโจทย์ใหม่: เมื่อเจอลูปเดิมอีกครั้ง เราต้องเขียนเส้นทางที่ปลอดภัยและรับผิดชอบกว่าเดิม มาร่วมเขียนบทที่ 5 กับเรา",
            v_cta_label: "ร่วมเขียนบทที่ 5 กับ NoHuman Lab →",
            v_cta_href: "mailto:hello@nohumanlab.com?subject=Horizon%20V%20%E2%80%94%20Collaborate%20with%20NoHuman%20Lab",
        },
        &items,
    )
}

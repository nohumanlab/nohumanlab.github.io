(function(){
  var wasmExports = null;
  var cleanupActive = null;

  var DICT = {
    th: {
      sectors: [
        {"angle":-2.56,"side":"left","shelfY":-68,"sector":"01 // จำลองอนาคต","driftPre":"ความเสี่ยง: ","driftVal":"ปล่อยหลุด","lockPre":"ทางพลาด: ","lockVal":"ตัดทิ้ง 100%","amp":28,"href":"#capabilities","code":"01 · จำลองก่อนลงมือจริง · ตัดทางเลือกที่ล้มเหลวทิ้ง 100%"},
        {"angle":2.56,"side":"left","shelfY":68,"sector":"02 // กติกาล็อกตาย","driftPre":"AI ลักไก่: ","driftVal":"จับไม่ได้","lockPre":"แก้ไขกติกา: ","lockVal":"0.00%","amp":28,"href":"#pipeline-trace","code":"02 · กติกาล็อกตาย (SHA-256) · ปิดช่อง AI ปั้นตัวเลขหลอก"},
        {"angle":-0.58,"side":"right","shelfY":-68,"sector":"03 // คุมผลลัพธ์จริง","driftPre":"ขึ้นงานจริง: ","driftVal":"พัง -12.5%","lockPre":"พิสูจน์จริง: ","lockVal":"เร็วขึ้น 3.95×","amp":30,"href":"#research","code":"03 · สกัดความพัง -12.5% ก่อนขึ้นระบบจริง ($0.14)"},
        {"angle":0.58,"side":"right","shelfY":68,"sector":"04 // พิสูจน์สมการ","driftPre":"เชื่อคำอ้าง: ","driftVal":"หลุด 10 จุด","lockPre":"คณิตศาสตร์: ","lockVal":"100% แท้","amp":28,"href":"#open-source","code":"04 · พิสูจน์คณิตศาสตร์แท้ 191 บท (lean --trust=0 · 224 รายการ)"}
      ],
      bif: {
        "gateLock":"ด่านคุมผลลัพธ์ทำงาน ($0.14)",
        "gateOpen":"ไร้ด่านตรวจ — ปล่อยขึ้นระบบจริง",
        "rightLock":"ผลลัพธ์ตรงเป้า (3.95× · พลาด\u00A00)",
        "rightOpen":"ระบบจริงพัง (-12.5% · เมมรั่ว\u00A03\u00A0GiB)"
      }
    },
    en: {
      sectors: [
        {"angle":-2.56,"side":"left","shelfY":-68,"sector":"01 // SIMULATION","driftPre":"BAD PATHS: ","driftVal":"UNCHECKED","lockPre":"FAILURES: ","lockVal":"CUT 100%","amp":28,"href":"#capabilities","code":"01 · Pre-launch simulation · failing paths eliminated"},
        {"angle":2.56,"side":"left","shelfY":68,"sector":"02 // GOVERNANCE","driftPre":"AI GAMING: ","driftVal":"UNDETECTED","lockPre":"RULE TAMPER: ","lockVal":"0.00%","amp":28,"href":"#pipeline-trace","code":"02 · Immutable guardrail · zero AI self-modification"},
        {"angle":-0.58,"side":"right","shelfY":-68,"sector":"03 // EXECUTION","driftPre":"LIVE DEPLOY: ","driftVal":"-12.5% LOSS","lockPre":"VERIFIED: ","lockVal":"3.95× FASTER","amp":30,"href":"#research","code":"03 · Prevented -12.5% prod loss ($0.14 gate)"},
        {"angle":0.58,"side":"right","shelfY":68,"sector":"04 // CERTAINTY","driftPre":"BLIND TRUST: ","driftVal":"10 FLAWS","lockPre":"MATH PROOF: ","lockVal":"100%","amp":28,"href":"#open-source","code":"04 · 191 Lean 4 (--trust=0) proofs · 224 sealed truths"}
      ],
      bif: {
        "gateLock":"Outcome Gate Engaged ($0.14 Audit)",
        "gateOpen":"No Gate — Deployed Blindly to Prod",
        "rightLock":"Verified Delivery (3.95× · 0 Loss)",
        "rightOpen":"Production Damage (-12.5% + 3 GiB Leak)"
      }
    },
    zh: {
      sectors: [
        {"angle":-2.56,"side":"left","shelfY":-68,"sector":"01 // 离线推演","driftPre":"风险路径: ","driftVal":"未加校验","lockPre":"失败分支: ","lockVal":"剪枝 100%","amp":28,"href":"#capabilities","code":"01 · 上线前离线推演 · 100% 剔除脆弱分支"},
        {"angle":2.56,"side":"left","shelfY":68,"sector":"02 // 宪章锁死","driftPre":"奖励劫持: ","driftVal":"无法察觉","lockPre":"规则篡改: ","lockVal":"0.00%","amp":28,"href":"#pipeline-trace","code":"02 · SHA-256 不可变护栏 · 零 AI 自改规则"},
        {"angle":-0.58,"side":"right","shelfY":-68,"sector":"03 // 硅片实测","driftPre":"直接上线: ","driftVal":"性能 -12.5%","lockPre":"实测交付: ","lockVal":"加速 3.95×","amp":30,"href":"#research","code":"03 · 以 $0.14 门控拦截 -12.5% 线上回归"},
        {"angle":0.58,"side":"right","shelfY":68,"sector":"04 // 形式证明","driftPre":"盲目轻信: ","driftVal":"10 项漏洞","lockPre":"数学证明: ","lockVal":"100% 通过","amp":28,"href":"#open-source","code":"04 · 191 项 Lean 4 (--trust=0) 证明 · 224 项封存真值"}
      ],
      bif: {
        "gateLock":"结果门控拦截（$0.14 实测审计）",
        "gateOpen":"无门控 — 盲目推入生产集群",
        "rightLock":"验证交付（3.95× · 0 回归）",
        "rightOpen":"线上事故（-12.5% · 3\u00A0GiB 泄漏）"
      }
    }
  };

  function initInstruments() {
    if (cleanupActive) { cleanupActive(); cleanupActive = null; }
    var canvas = document.getElementById('rehoboam-canvas');
    if (!canvas) return;
    var ctx = canvas.getContext('2d');
    var cardBox = document.getElementById('hero-card-box');

    var rawLang = document.documentElement.getAttribute('lang') || 'en';
    var langKey = (rawLang === 'th') ? 'th' : (rawLang.indexOf('zh') === 0 ? 'zh' : 'en');
    var sectors = DICT[langKey].sectors;
    var bifLabels = DICT[langKey].bif;
    var centerLocked = ["OUTCOME", "ENFORCED"];
    var centerDrift = ["UNBOUNDED", "RISK"];

    var smokeAtlas = document.createElement('canvas');
    smokeAtlas.width = 320;
    smokeAtlas.height = 320;
    var sctx = smokeAtlas.getContext('2d');
    var bakedInk = '';

    function bakeSmokeAtlas(inkRgb) {
      if (bakedInk === inkRgb) return;
      bakedInk = inkRgb;
      sctx.clearRect(0, 0, 320, 320);
      for (var i = 0; i < 18; i++) {
        var u = (i / 17) - 0.5;
        var ang = Math.PI * 0.96 + u * 1.30;
        var env = Math.exp(-(u * u) * 3.4);
        var dist = 72 + env * 16 + (i % 3) * 4;
        var px = 160 + Math.cos(ang) * dist;
        var py = 160 + Math.sin(ang) * dist;
        var rad = 18 + env * 26;
        var g = sctx.createRadialGradient(px, py, 2, px, py, rad);
        g.addColorStop(0, 'rgba(' + inkRgb + ',' + (0.14 * env + 0.025).toFixed(3) + ')');
        g.addColorStop(0.55, 'rgba(' + inkRgb + ',' + (0.05 * env).toFixed(3) + ')');
        g.addColorStop(1, 'rgba(' + inkRgb + ',0)');
        sctx.fillStyle = g;
        sctx.beginPath();
        sctx.arc(px, py, rad, 0, Math.PI * 2);
        sctx.fill();
      }
    }

    var mobileChips = document.querySelectorAll('[data-sector-idx]');
    var btnDrift = document.getElementById('mode-drift');
    var btnEnforce = document.getElementById('mode-enforce');
    var readout = document.getElementById('sector-readout');
    var jumpLink = document.getElementById('sector-jump-link');

    var reducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    var mode = reducedMotion ? 'enforce' : 'drift';
    var chaos = reducedMotion ? 0.0 : 0.95;
    var selectedIdx = 2, hoverIdx = -1, t = 0, hitBoxes = [];
    var ringVisible = true, ringRaf = 0, introTimer = 0;
    var cardHover = false, ringStoryMs = 0, ringLastNow = 0, ringManualUntil = 0;

    if (cardBox) {
      cardBox.addEventListener('mouseenter', function(){ cardHover = true; });
      cardBox.addEventListener('mouseleave', function(){ cardHover = false; ringLastNow = 0; });
    }

    function loadWasmKernel() {
      if (wasmExports || typeof WebAssembly === 'undefined') return;
      if (window.__NHL_WASM_B64__) {
        try {
          var bin = atob(window.__NHL_WASM_B64__);
          var bytes = new Uint8Array(bin.length);
          for (var i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
          WebAssembly.instantiate(bytes, {}).then(function(res){
            wasmExports = res.instance.exports;
            scheduleRing();
            scheduleBif();
            scheduleHz();
          }).catch(function(){});
        } catch (e) {}
        return;
      }
      var wasmUrl = canvas.getAttribute('data-wasm-src') || '/assets/wasm/rehoboam_ring.wasm';
      fetch(wasmUrl).then(function(r){ return r.arrayBuffer(); }).then(function(buf){
        return WebAssembly.instantiate(buf, {});
      }).then(function(res){
        wasmExports = res.instance.exports;
        scheduleRing();
        scheduleBif();
        scheduleHz();
      }).catch(function(){});
    }

    function pinRingManual() {
      ringManualUntil = performance.now() + 15000;
    }

    function setMode(nextMode) {
      if (introTimer) { clearTimeout(introTimer); introTimer = 0; }
      mode = nextMode;
      scheduleRing();
    }

    function syncSectorDom(idx) {
      selectedIdx = idx;
      if (readout && sectors[idx]) readout.textContent = sectors[idx].code;
      if (jumpLink && sectors[idx]) jumpLink.setAttribute('href', sectors[idx].href);
      mobileChips.forEach(function(ch){
        var isSel = parseInt(ch.getAttribute('data-sector-idx') || '-1', 10) === selectedIdx;
        ch.classList.toggle('is-selected', isSel);
        ch.setAttribute('aria-pressed', isSel ? 'true' : 'false');
      });
    }

    function angleDiff(a, b) {
      var d = a - b;
      while (d > Math.PI) d -= Math.PI * 2;
      while (d < -Math.PI) d += Math.PI * 2;
      return d;
    }

    function selectSector(idx, navigateIfRepeat) {
      if (!sectors[idx]) return;
      if (navigateIfRepeat && selectedIdx === idx) {
        var dest = document.querySelector(sectors[idx].href);
        if (dest) dest.scrollIntoView({ behavior: 'smooth' });
      }
      syncSectorDom(idx);
      scheduleRing();
    }

    mobileChips.forEach(function(ch){
      ch.addEventListener('click', function(){
        pinRingManual();
        selectSector(parseInt(ch.getAttribute('data-sector-idx') || '0', 10), false);
      });
    });

    if (btnDrift) btnDrift.addEventListener('click', function(){ pinRingManual(); setMode('drift'); });
    if (btnEnforce) btnEnforce.addEventListener('click', function(){ pinRingManual(); setMode('enforce'); });

    function resize() {
      var rect = canvas.getBoundingClientRect();
      var dpr = Math.min(window.devicePixelRatio || 1, 2);
      canvas.width = Math.max(1, Math.floor(rect.width * dpr));
      canvas.height = Math.max(1, Math.floor(rect.height * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      if (cardBox) cardBox.classList.toggle('is-compact', rect.width < 520);
      scheduleRing();
    }

    canvas.addEventListener('mousemove', function(e){
      var rect = canvas.getBoundingClientRect(), mx = e.clientX - rect.left, my = e.clientY - rect.top, found = -1;
      for (var i = 0; i < hitBoxes.length; i++) {
        var b = hitBoxes[i];
        if (mx >= b.x1 && mx <= b.x2 && my >= b.y1 && my <= b.y2) { found = b.idx; break; }
      }
      if (found !== hoverIdx) { hoverIdx = found; scheduleRing(); }
      canvas.style.cursor = 'pointer';
    });

    canvas.addEventListener('mouseleave', function(){
      if (hoverIdx !== -1) { hoverIdx = -1; scheduleRing(); }
    });

    canvas.addEventListener('click', function(){
      pinRingManual();
      if (hoverIdx >= 0) selectSector(hoverIdx, true);
      else setMode(mode === 'enforce' ? 'drift' : 'enforce');
    });

    var ringTouchX = 0, ringTouchY = 0;
    canvas.addEventListener('touchstart', function(e){
      if (!e.touches || e.touches.length !== 1) return;
      ringTouchX = e.touches[0].clientX;
      ringTouchY = e.touches[0].clientY;
    }, { passive: true });
    canvas.addEventListener('touchend', function(e){
      if (!e.changedTouches || e.changedTouches.length !== 1) return;
      var dx = e.changedTouches[0].clientX - ringTouchX;
      var dy = e.changedTouches[0].clientY - ringTouchY;
      if (Math.abs(dx) > 40 && Math.abs(dx) > Math.abs(dy) * 1.4) {
        pinRingManual();
        var step = dx < 0 ? 1 : -1;
        selectSector((selectedIdx + step + sectors.length) % sectors.length, false);
      }
    }, { passive: true });

    canvas.addEventListener('keydown', function(e){
      if (e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        pinRingManual();
        setMode(mode === 'enforce' ? 'drift' : 'enforce');
      } else if (e.key === 'ArrowRight') {
        e.preventDefault();
        pinRingManual();
        selectSector((selectedIdx + 1) % sectors.length, false);
      } else if (e.key === 'ArrowLeft') {
        e.preventDefault();
        pinRingManual();
        selectSector((selectedIdx + sectors.length - 1) % sectors.length, false);
      }
    });

    function spikeAtFallback(theta) {
      var sum = 0;
      for (var i = 0; i < sectors.length; i++) {
        var s = sectors[i], d = Math.abs(angleDiff(theta, s.angle)), focus = (i === selectedIdx || i === hoverIdx) ? 1.22 : 1.0;
        var amp = (9.5 + chaos * (s.amp * 0.85 - 9.5)) * focus;
        sum += amp * (Math.exp(-d * (14.0 - chaos * 3.8)) + 0.22 * Math.exp(-(d * d) / 0.016));
      }
      return sum;
    }

    function renderRingOnce() {
      if (ringRaf) { cancelAnimationFrame(ringRaf); ringRaf = 0; }
      var now = performance.now();
      if (!reducedMotion) {
        var dt = ringLastNow ? Math.min(100, Math.max(0, now - ringLastNow)) : 16;
        ringLastNow = now;
        if (!cardHover && now >= ringManualUntil) {
          ringStoryMs = (ringStoryMs + dt) % 16800;
          // 16.8s autonomous storytelling loop:
          // 0..3.6s: Unchecked Risk (shows failure modes)
          // 3.6..16.8s: Outcome Enforced + step smoothly across Sectors 01 -> 02 -> 03 -> 04
          if (ringStoryMs < 3600) {
            if (mode !== 'drift') mode = 'drift';
          } else {
            if (mode !== 'enforce') mode = 'enforce';
            var autoSec = Math.min(3, Math.floor((ringStoryMs - 3600) / 3300));
            if (selectedIdx !== autoSec) syncSectorDom(autoSec);
          }
        }
      }
      var targetChaos = (mode === 'drift') ? 1.0 : 0.0;
      if (!reducedMotion) {
        t += 0.018;
        chaos += (targetChaos - chaos) * 0.085;
        if (Math.abs(targetChaos - chaos) <= 0.002) chaos = targetChaos;
      } else {
        chaos = targetChaos;
      }

      var isDrift = mode === 'drift';
      if (btnDrift && btnEnforce) {
        btnDrift.classList.toggle('is-active', isDrift);
        btnDrift.setAttribute('aria-pressed', isDrift ? 'true' : 'false');
        btnEnforce.classList.toggle('is-active', !isDrift);
        btnEnforce.setAttribute('aria-pressed', !isDrift ? 'true' : 'false');
      }

      var w = canvas.clientWidth, h = canvas.clientHeight;
      if (!w || !h) return;

      var isDark = document.documentElement.getAttribute('data-theme') === 'dark';
      var bg = isDark ? '#111110' : '#f8f8f7', inkRgb = isDark ? '245, 245, 243' : '10, 10, 10';
      var fgHex = isDark ? '#f5f5f3' : '#0a0a0a', mutedHex = isDark ? '#b0b0ac' : '#4b5158';
      var signalHex = isDark ? '#ef4444' : '#b91c1c';

      ctx.fillStyle = bg;
      ctx.fillRect(0, 0, w, h);

      var showFullCallouts = w >= 520;
      var cx = w * 0.5, cy = h * 0.50;
      var baseR = showFullCallouts ? Math.min(w * 0.138, h * 0.235, 76) : Math.min(w * 0.22, h * 0.28, 76);

      ctx.save();
      ctx.setLineDash([3, 5]);
      ctx.strokeStyle = 'rgba(' + inkRgb + ',' + (0.22 * (1 - chaos * 0.75)).toFixed(3) + ')';
      ctx.lineWidth = 0.9;
      ctx.beginPath(); ctx.arc(cx, cy, baseR + 13, 0, Math.PI * 2); ctx.stroke();
      ctx.restore();
      if (!reducedMotion && now >= ringManualUntil) {
        var ringProg = ringStoryMs / 16800;
        ctx.strokeStyle = isDrift ? signalHex : ('rgba(' + inkRgb + ',0.38)');
        ctx.lineWidth = 1.4;
        ctx.beginPath();
        ctx.arc(cx, cy, baseR + 13, -Math.PI * 0.5, -Math.PI * 0.5 + ringProg * Math.PI * 2);
        ctx.stroke();
      }

      if (chaos > 0.004) {
        bakeSmokeAtlas(inkRgb);
        var drawSize = (baseR / 76) * 280;
        ctx.save();
        ctx.globalAlpha = Math.min(1, chaos);
        ctx.drawImage(smokeAtlas, cx - drawSize * 0.5, cy - drawSize * 0.5, drawSize, drawSize);
        ctx.restore();
      }

      var tipsX = [0, 0, 0, 0], tipsY = [0, 0, 0, 0];

      if (wasmExports) {
        wasmExports.step_ring(t, chaos, cx, cy, baseR, selectedIdx, hoverIdx);
        var mem = wasmExports.memory.buffer;
        var ringVerts = 181;
        var ringArr = new Float32Array(mem, wasmExports.ring_xy_ptr(), 11 * ringVerts * 2);
        var innerArr = new Float32Array(mem, wasmExports.inner_xy_ptr(), 121 * 2);
        var tipsArr = new Float32Array(mem, wasmExports.tips_xy_ptr(), 8);

        for (var s = 0; s < 11; s++) {
          var frac = s / 10, sAlpha = s === 0 ? 0.95 : (0.10 + (1 - frac) * 0.20);
          var base = s * ringVerts * 2;
          ctx.beginPath();
          ctx.moveTo(ringArr[base], ringArr[base + 1]);
          for (var j = 1; j < ringVerts; j++) {
            var o = base + j * 2;
            ctx.lineTo(ringArr[o], ringArr[o + 1]);
          }
          ctx.closePath();
          ctx.fillStyle = 'rgba(' + inkRgb + ',' + (sAlpha * 0.34).toFixed(3) + ')'; ctx.fill();
          ctx.strokeStyle = 'rgba(' + inkRgb + ',' + sAlpha.toFixed(3) + ')'; ctx.lineWidth = s === 0 ? 1.5 : 0.75; ctx.stroke();
        }

        ctx.beginPath();
        ctx.moveTo(innerArr[0], innerArr[1]);
        for (var k = 1; k < 121; k++) ctx.lineTo(innerArr[k * 2], innerArr[k * 2 + 1]);
        ctx.closePath(); ctx.fillStyle = bg; ctx.fill();

        for (var ti = 0; ti < 4; ti++) {
          tipsX[ti] = tipsArr[ti * 2];
          tipsY[ti] = tipsArr[ti * 2 + 1];
        }
      } else {
        for (var s2 = 0; s2 < 11; s2++) {
          var frac2 = s2 / 10, sAlpha2 = s2 === 0 ? 0.95 : (0.10 + (1 - frac2) * 0.20);
          ctx.beginPath();
          for (var j2 = 0; j2 <= 180; j2++) {
            var ang = (j2 / 180) * Math.PI * 2 - Math.PI;
            var rad = baseR + 2.0 + frac2 * (1.5 + chaos * 4.0) + spikeAtFallback(ang) * (1 - frac2 * 0.52);
            var px = cx + Math.cos(ang) * rad, py = cy + Math.sin(ang) * rad;
            if (j2 === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
          }
          ctx.closePath();
          ctx.fillStyle = 'rgba(' + inkRgb + ',' + (sAlpha2 * 0.34).toFixed(3) + ')'; ctx.fill();
          ctx.strokeStyle = 'rgba(' + inkRgb + ',' + sAlpha2.toFixed(3) + ')'; ctx.lineWidth = s2 === 0 ? 1.5 : 0.75; ctx.stroke();
        }
        ctx.beginPath(); ctx.arc(cx + chaos * 4.2, cy, baseR - 0.5, 0, Math.PI * 2); ctx.fillStyle = bg; ctx.fill();
        for (var ti2 = 0; ti2 < 4; ti2++) {
          var tr = baseR + 3.6 + spikeAtFallback(sectors[ti2].angle) * 0.92;
          tipsX[ti2] = cx + Math.cos(sectors[ti2].angle) * tr;
          tipsY[ti2] = cy + Math.sin(sectors[ti2].angle) * tr;
        }
      }

      var shiftX = chaos * 3.6;
      var pair = isDrift ? centerDrift : centerLocked;
      ctx.textAlign = 'center';
      ctx.font = '600 11.5px "Geist Mono", ui-monospace, monospace';
      ctx.fillStyle = isDrift ? signalHex : fgHex;
      ctx.fillText(pair[0], cx + shiftX, cy - 3);
      ctx.font = '500 10.5px "Geist Mono", ui-monospace, monospace';
      ctx.fillStyle = mutedHex;
      ctx.fillText(pair[1], cx + shiftX, cy + 12);

      hitBoxes = [];

      sectors.forEach(function(sec, idx){
        var tx = tipsX[idx], ty = tipsY[idx];
        var active = idx === selectedIdx || idx === hoverIdx, col = isDrift ? signalHex : fgHex;

        ctx.strokeStyle = col; ctx.lineWidth = active ? 1.4 : 0.9;
        ctx.beginPath(); ctx.arc(tx, ty, active ? 5.2 : 4.0, 0, Math.PI * 2); ctx.stroke();
        ctx.fillStyle = col; ctx.beginPath(); ctx.arc(tx, ty, 1.5, 0, Math.PI * 2); ctx.fill();

        if (!showFullCallouts) {
          hitBoxes.push({ idx: idx, x1: tx - 16, x2: tx + 16, y1: ty - 16, y2: ty + 16 });
          return;
        }

        var shelfY = sec.shelfY < 0 ? Math.max(44, cy - 78) : Math.min(h - 16, cy + 78);
        var dir = sec.side === 'left' ? -1 : 1;
        var margin = 10;
        var fullEndX = sec.side === 'left' ? margin : (w - margin);
        var elbowX = sec.side === 'left' ? Math.min(tx - 16, cx - baseR - 36) : Math.max(tx + 16, cx + baseR + 36);

        ctx.strokeStyle = active ? col : ('rgba(' + inkRgb + ',0.30)');
        ctx.lineWidth = active ? 1.1 : 0.75;
        ctx.beginPath();
        ctx.moveTo(tx + dir * 5, ty);
        ctx.lineTo(elbowX, shelfY);
        ctx.lineTo(fullEndX, shelfY);
        ctx.stroke();

        ctx.save();
        ctx.textAlign = sec.side === 'left' ? 'left' : 'right';
        ctx.font = '600 11.5px "Geist", "Noto Sans Thai Looped", -apple-system, sans-serif';
        ctx.fillStyle = fgHex;
        ctx.fillText(sec.sector, fullEndX, shelfY - 19);

        var pre = isDrift ? sec.driftPre : sec.lockPre, val = isDrift ? sec.driftVal : sec.lockVal;
        var valFont = '600 11.5px "Geist Mono", "Noto Sans Thai Looped", sans-serif';
        var preFont = '400 11.5px "Geist", "Noto Sans Thai Looped", sans-serif';
        ctx.font = valFont; var valW = ctx.measureText(val).width;
        ctx.font = preFont; var preW = ctx.measureText(pre).width;

        if (sec.side === 'left') {
          ctx.fillStyle = mutedHex; ctx.fillText(pre, fullEndX, shelfY - 5);
          ctx.font = valFont; ctx.fillStyle = col; ctx.fillText(val, fullEndX + preW, shelfY - 5);
          hitBoxes.push({ idx: idx, x1: fullEndX, x2: Math.max(fullEndX + preW + valW + 8, tx + 8), y1: shelfY - 32, y2: Math.max(shelfY + 8, ty + 8) });
        } else {
          ctx.font = valFont; ctx.fillStyle = col; ctx.fillText(val, fullEndX, shelfY - 5);
          ctx.font = preFont; ctx.fillStyle = mutedHex; ctx.fillText(pre, fullEndX - valW, shelfY - 5);
          hitBoxes.push({ idx: idx, x1: Math.min(fullEndX - valW - preW - 8, tx - 8), x2: fullEndX, y1: shelfY - 32, y2: Math.max(shelfY + 8, ty + 8) });
        }
        ctx.restore();
      });

      if (!reducedMotion && ringVisible) {
        ringRaf = requestAnimationFrame(renderRingOnce);
      }
    }

    function scheduleRing() {
      if (!ringRaf && ringVisible) ringRaf = requestAnimationFrame(renderRingOnce);
    }

    var bifCanvas = document.getElementById('bifurcation-canvas');
    var bifSection = document.getElementById('pipeline-trace');
    var btnGateOpen = document.getElementById('gate-open-btn');
    var btnGateLock = document.getElementById('gate-lock-btn');
    var elGateStatus = document.getElementById('bif-gate-status');
    var elRightStatus = document.getElementById('bif-right-status');
    var gateLocked = reducedMotion ? true : false;
    var gateAnim = gateLocked ? 1.0 : 0.0, bt = 0;
    var bifVisible = false, bifHover = false, bifRaf = 0;
    var bifStoryMs = 0, bifLastNow = 0, bifManualUntil = 0;
    var spreads = [-0.86, -0.68, -0.52, -0.36, -0.22, -0.10, 0.10, 0.22, 0.36, 0.52, 0.68, 0.86];

    function syncGateHud() {
      if (btnGateOpen && btnGateLock) {
        btnGateOpen.classList.toggle('is-active', !gateLocked);
        btnGateOpen.setAttribute('aria-pressed', !gateLocked ? 'true' : 'false');
        btnGateLock.classList.toggle('is-active', gateLocked);
        btnGateLock.setAttribute('aria-pressed', gateLocked ? 'true' : 'false');
      }
      if (elGateStatus) {
        elGateStatus.textContent = gateLocked ? bifLabels.gateLock : bifLabels.gateOpen;
        elGateStatus.classList.toggle('is-danger', !gateLocked);
      }
      if (elRightStatus) {
        elRightStatus.textContent = gateLocked ? bifLabels.rightLock : bifLabels.rightOpen;
        elRightStatus.classList.toggle('is-danger', !gateLocked);
      }
    }

    function pinBifManual(locked) {
      bifManualUntil = performance.now() + 15000;
      gateLocked = locked;
      syncGateHud();
      scheduleBif();
    }

    if (btnGateOpen) btnGateOpen.addEventListener('click', function(){ pinBifManual(false); });
    if (btnGateLock) btnGateLock.addEventListener('click', function(){ pinBifManual(true); });
    if (bifSection) {
      bifSection.addEventListener('mouseenter', function(){ bifHover = true; });
      bifSection.addEventListener('mouseleave', function(){ bifHover = false; bifLastNow = 0; });
    }
    if (bifCanvas) {
      bifCanvas.addEventListener('click', function(){ pinBifManual(!gateLocked); });
      bifCanvas.addEventListener('keydown', function(e){
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          pinBifManual(!gateLocked);
        }
      });
    }

    function resizeBif() {
      if (!bifCanvas) return;
      var r = bifCanvas.getBoundingClientRect(), dpr = Math.min(window.devicePixelRatio || 1, 2);
      if (!r.width || !r.height) return;
      bifCanvas.width = Math.max(1, Math.floor(r.width * dpr));
      bifCanvas.height = Math.max(1, Math.floor(r.height * dpr));
      bifCanvas.getContext('2d').setTransform(dpr, 0, 0, dpr, 0, 0);
      scheduleBif();
    }

    function renderBifOnce() {
      if (bifRaf) { cancelAnimationFrame(bifRaf); bifRaf = 0; }
      if (!bifCanvas) return;
      var bctx = bifCanvas.getContext('2d');
      var w = bifCanvas.clientWidth, h = bifCanvas.clientHeight;
      if (!w || !h) return;

      var now = performance.now();
      var cycleDur = 9600; // 4.2s Unchecked Failure Fan -> 5.4s Outcome Gate Engaged ($0.14 Intercept)
      if (!reducedMotion) {
        var dt = bifLastNow ? Math.min(100, Math.max(0, now - bifLastNow)) : 16;
        bifLastNow = now;
        if (!bifHover && now >= bifManualUntil) {
          bifStoryMs = (bifStoryMs + dt) % cycleDur;
          var wantLocked = bifStoryMs >= 4200;
          if (gateLocked !== wantLocked) {
            gateLocked = wantLocked;
            syncGateHud();
          }
        }
      }

      var targetGate = gateLocked ? 1.0 : 0.0;
      if (!reducedMotion) {
        bt += 0.022;
        gateAnim += (targetGate - gateAnim) * 0.095;
        if (Math.abs(targetGate - gateAnim) <= 0.002) gateAnim = targetGate;
      } else {
        gateAnim = targetGate;
      }

      var isDark = document.documentElement.getAttribute('data-theme') === 'dark';
      var bg = isDark ? '#111110' : '#f8f8f7';
      var fg = isDark ? '#f5f5f3' : '#0a0a0a';
      var grid = isDark ? 'rgba(255,255,255,0.08)' : 'rgba(0,0,0,0.07)';
      var sig = isDark ? '#ef4444' : '#b91c1c';
      var sigRgba = isDark ? '239,68,68' : '185,28,28';

      bctx.fillStyle = bg;
      bctx.fillRect(0, 0, w, h);

      var midY = h * 0.50, startX = 20, gateX = w * 0.50, endX = w - 20;

      bctx.strokeStyle = grid;
      bctx.lineWidth = 1;
      bctx.beginPath(); bctx.moveTo(0, midY); bctx.lineTo(w, midY); bctx.stroke();

      var strokeCol = 'rgba(' + sigRgba + ',' + (0.30 + (1 - gateAnim) * 0.44).toFixed(2) + ')';

      if (wasmExports) {
        wasmExports.step_bifurcation(bt, gateAnim, w, h);
        var bSteps = 33;
        var bifArr = new Float32Array(wasmExports.memory.buffer, wasmExports.bif_xy_ptr(), 12 * bSteps * 2);
        bctx.save();
        bctx.setLineDash([4, 4]);
        bctx.strokeStyle = strokeCol;
        bctx.lineWidth = 1.2;
        for (var i = 0; i < 12; i++) {
          var base = i * bSteps * 2;
          bctx.beginPath();
          bctx.moveTo(bifArr[base], bifArr[base + 1]);
          for (var s = 1; s < bSteps; s++) {
            var o = base + s * 2;
            bctx.lineTo(bifArr[o], bifArr[o + 1]);
          }
          bctx.stroke();
        }
        bctx.restore();
        bctx.fillStyle = sig;
        for (var k = 0; k < 12; k++) {
          var tipO = (k * bSteps + (bSteps - 1)) * 2;
          bctx.beginPath(); bctx.arc(bifArr[tipO], bifArr[tipO + 1], 2.5, 0, Math.PI * 2); bctx.fill();
        }
      } else {
        for (var i2 = 0; i2 < spreads.length; i2++) {
          var sp = spreads[i2], maxEndX = gateX + (1 - gateAnim) * (endX - gateX);
          bctx.save();
          bctx.setLineDash([4, 4]);
          bctx.strokeStyle = strokeCol;
          bctx.lineWidth = 1.2;
          bctx.beginPath();
          for (var s2 = 0; s2 <= 32; s2++) {
            var u = s2 / 32, curX = startX + u * (maxEndX - startX);
            var div = Math.max(0, (curX - 56) / (endX - startX));
            var curY = midY + (div * div) * sp * (h * 0.40);
            if (s2 === 0) bctx.moveTo(curX, curY); else bctx.lineTo(curX, curY);
          }
          bctx.stroke();
          bctx.restore();
        }
      }

      var gapHalf = 9 + (1 - gateAnim) * (h * 0.38);
      bctx.strokeStyle = gateLocked ? fg : sig;
      bctx.lineWidth = 2.2;
      bctx.beginPath();
      bctx.moveTo(gateX, 14); bctx.lineTo(gateX, Math.max(14, midY - gapHalf));
      bctx.moveTo(gateX, Math.min(h - 14, midY + gapHalf)); bctx.lineTo(gateX, h - 14);
      bctx.stroke();

      bctx.strokeStyle = fg;
      bctx.lineWidth = 2.2;
      bctx.beginPath(); bctx.moveTo(startX, midY); bctx.lineTo(endX, midY); bctx.stroke();

      // Continuous dual streaming telemetry packets (zero-click live flow!)
      for (var pk = 0; pk < 2; pk++) {
        var pu = reducedMotion ? 0.75 : (((bt * 0.26) + pk * 0.5) % 1.0);
        var px = startX + pu * (endX - startX);
        bctx.fillStyle = (!gateLocked && pu > 0.50) ? sig : fg;
        bctx.beginPath(); bctx.arc(px, midY, 3.8, 0, Math.PI * 2); bctx.fill();
      }

      bctx.fillStyle = fg;
      bctx.beginPath(); bctx.arc(startX, midY, 4.2, 0, Math.PI * 2); bctx.fill();
      bctx.strokeStyle = gateLocked ? fg : sig;
      bctx.lineWidth = 1.5;
      bctx.beginPath(); bctx.arc(endX, midY, 6.5, 0, Math.PI * 2); bctx.stroke();
      bctx.fillStyle = gateLocked ? fg : sig;
      bctx.beginPath(); bctx.arc(endX, midY, 2.5, 0, Math.PI * 2); bctx.fill();

      // Subtle bottom story-beat progress bar
      if (!reducedMotion && now >= bifManualUntil) {
        var bProg = bifStoryMs / cycleDur;
        bctx.fillStyle = gateLocked ? (isDark ? 'rgba(245,245,243,0.28)' : 'rgba(10,10,10,0.24)') : sig;
        bctx.fillRect(0, h - 2.5, w * bProg, 2.5);
      }

      if (!reducedMotion && bifVisible) {
        bifRaf = requestAnimationFrame(renderBifOnce);
      }
    }

    function scheduleBif() {
      if (!bifRaf && bifVisible) bifRaf = requestAnimationFrame(renderBifOnce);
    }

    var hzHud = document.getElementById('hz-hud-canvas');
    var hzShell = document.querySelector('[data-horizons-console]');
    var hudCtx = hzHud ? hzHud.getContext('2d') : null;
    var hzVisible = false, hzRaf = 0, hzTime = 0;

    function syncHzCanvasSize() {
      if (!hzHud || !hudCtx) return false;
      var w = hzHud.clientWidth, h = hzHud.clientHeight;
      if (!w || !h) return false;
      var dpr = Math.min(window.devicePixelRatio || 1, 2);
      var tw = Math.max(1, Math.floor(w * dpr));
      var th = Math.max(1, Math.floor(h * dpr));
      if (hzHud.width !== tw || hzHud.height !== th) {
        hzHud.width = tw;
        hzHud.height = th;
      }
      hudCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
      return true;
    }

    function resizeHz() {
      if (syncHzCanvasSize()) scheduleHz();
    }

    function drawVernierArc(hc, cx, cy, R, rot, inkRgb, signalHex, bg, showSatellite) {
      hc.save();
      hc.setLineDash([4, 6]);
      hc.strokeStyle = 'rgba(' + inkRgb + ',0.22)';
      hc.lineWidth = 0.95;
      hc.beginPath(); hc.arc(cx, cy, R, rot, rot + Math.PI * 2); hc.stroke();
      hc.restore();

      hc.strokeStyle = 'rgba(' + inkRgb + ',0.20)';
      hc.lineWidth = 0.8;
      for (var i = 0; i < 24; i++) {
        var a = rot + (i / 24) * Math.PI * 2;
        var r0 = (i % 2 === 0) ? R - 3.5 : R - 1.8;
        hc.beginPath();
        hc.moveTo(cx + Math.cos(a) * r0, cy + Math.sin(a) * r0);
        hc.lineTo(cx + Math.cos(a) * (R + 1.5), cy + Math.sin(a) * (R + 1.5));
        hc.stroke();
      }

      if (showSatellite) {
        var sa = -rot * 1.6;
        var sx = cx + Math.cos(sa) * R, sy = cy + Math.sin(sa) * R;
        hc.strokeStyle = signalHex;
        hc.globalAlpha = 0.36;
        hc.lineWidth = 1.5;
        hc.beginPath(); hc.arc(cx, cy, R, sa - 0.32, sa); hc.stroke();
        hc.globalAlpha = 1;
        hc.fillStyle = bg;
        hc.strokeStyle = signalHex;
        hc.lineWidth = 1.9;
        hc.beginPath(); hc.arc(sx, sy, 3.8, 0, Math.PI * 2); hc.fill(); hc.stroke();
      }
    }

    function renderHzOnce() {
      if (hzRaf) { cancelAnimationFrame(hzRaf); hzRaf = 0; }
      if (!hzHud || !hudCtx || !hzShell) return;
      if (!syncHzCanvasSize()) return;

      var w = hzHud.clientWidth, h = hzHud.clientHeight;
      hudCtx.clearRect(0, 0, w, h);

      var viewMode = hzShell.getAttribute('data-hz-mode') || 'wasm';
      if (viewMode !== 'wasm') return;

      if (!reducedMotion) hzTime += 0.028;
      var activeIdx = parseInt(hzShell.getAttribute('data-active-hz') || '0', 10);
      var storyProg = parseFloat(hzShell.getAttribute('data-story-p') || '0');
      var isDark = document.documentElement.getAttribute('data-theme') === 'dark';
      var bg = isDark ? '#080808' : '#ffffff';
      var inkRgb = isDark ? '245, 245, 243' : '10, 10, 10';
      var signalHex = isDark ? '#ef4444' : '#b91c1c';

      // Exact fitted 960x536 box inside the 16:9 viewport
      var scale = Math.min(w / 960, h / 536);
      var dw = 960 * scale, dh = 536 * scale;
      var ox = (w - dw) * 0.5, oy = (h - dh) * 0.5;
      var cx = w * 0.5, cy = h * 0.5;
      var startAng = -Math.PI * 0.5;
      var endAng = startAng + Math.min(1, Math.max(0, storyProg)) * Math.PI * 2;

      if (activeIdx === 0) {
        // Plate I (Horse — 100% still): Rotating outer vernier + radial chapter story arc + 3-o'clock pulse
        var rH = dh * 0.456;
        drawVernierArc(hudCtx, cx, cy, rH, hzTime * 0.22, inkRgb, signalHex, bg, false);
        if (storyProg > 0.005) {
          hudCtx.strokeStyle = signalHex;
          hudCtx.globalAlpha = 0.55;
          hudCtx.lineWidth = 1.6;
          hudCtx.beginPath(); hudCtx.arc(cx, cy, rH, startAng, endAng); hudCtx.stroke();
          hudCtx.globalAlpha = 1;
        }
        var pHorse = (hzTime * 0.55) % 1;
        hudCtx.strokeStyle = signalHex;
        hudCtx.globalAlpha = 0.45 * (1 - pHorse);
        hudCtx.lineWidth = 1.4;
        hudCtx.beginPath();
        hudCtx.arc(cx + dh * 0.425, cy, 5 + pHorse * 13, 0, Math.PI * 2);
        hudCtx.stroke();
        hudCtx.globalAlpha = 1;
      } else if (activeIdx === 1) {
        // Plate II (Bison — 100% still): Concentric containment shockwave ripples at the glass barrier
        var hitX = ox + dw * 0.773, hitY = oy + dh * 0.495;
        for (var k = 0; k < 2; k++) {
          var rp = ((hzTime * 0.42) + k * 0.5) % 1;
          hudCtx.strokeStyle = signalHex;
          hudCtx.globalAlpha = 0.44 * (1 - rp);
          hudCtx.lineWidth = 1.35;
          hudCtx.beginPath();
          hudCtx.arc(hitX, hitY, dh * (0.025 + rp * 0.22), -Math.PI * 0.5, Math.PI * 0.5);
          hudCtx.stroke();
        }
        hudCtx.globalAlpha = 1;
      } else if (activeIdx === 2) {
        // Plate III (Eagle — 100% still): Counter-rotating orbital vernier + radial story arc
        var syE = oy + dh * 0.262, rE = dh * 0.148;
        drawVernierArc(hudCtx, cx, syE, rE, hzTime * 0.32, inkRgb, signalHex, bg, true);
        if (storyProg > 0.005) {
          hudCtx.strokeStyle = signalHex;
          hudCtx.globalAlpha = 0.52;
          hudCtx.lineWidth = 1.5;
          hudCtx.beginPath(); hudCtx.arc(cx, syE, rE, startAng, endAng); hudCtx.stroke();
          hudCtx.globalAlpha = 1;
        }
      } else if (activeIdx === 3) {
        // Plate IV (Fly — 100% still): Sweeping causal-scan radar line + radial reticle progress arc
        var Rf = dh * 0.435;
        var scanA = hzTime * 0.42;
        hudCtx.strokeStyle = signalHex;
        hudCtx.globalAlpha = 0.34;
        hudCtx.lineWidth = 1.15;
        hudCtx.beginPath();
        hudCtx.moveTo(cx, cy);
        hudCtx.lineTo(cx + Math.cos(scanA) * Rf, cy + Math.sin(scanA) * Rf);
        hudCtx.stroke();
        if (storyProg > 0.005) {
          hudCtx.globalAlpha = 0.50;
          hudCtx.lineWidth = 1.5;
          hudCtx.beginPath(); hudCtx.arc(cx, cy, Rf, startAng, endAng); hudCtx.stroke();
        }
        var pFly = (hzTime * 0.50) % 1;
        hudCtx.globalAlpha = 0.38 * (1 - pFly);
        hudCtx.beginPath();
        hudCtx.arc(cx, cy, 8 + pFly * 22, 0, Math.PI * 2);
        hudCtx.stroke();
        hudCtx.globalAlpha = 1;
      } else {
        // Plate V (Unwritten): Rotating vernier satellite & breathing crimson origin pulse over EMPTY_RING_SVG
        var s5 = Math.min(w / 640, h / 360);
        var dh5 = 360 * s5, r5 = dh5 * 0.405;
        drawVernierArc(hudCtx, cx, cy, r5, hzTime * 0.24, inkRgb, signalHex, bg, true);
        if (storyProg > 0.005) {
          hudCtx.strokeStyle = signalHex;
          hudCtx.globalAlpha = 0.55;
          hudCtx.lineWidth = 1.6;
          hudCtx.beginPath(); hudCtx.arc(cx, cy, r5, startAng, endAng); hudCtx.stroke();
          hudCtx.globalAlpha = 1;
        }
        var p5 = (hzTime * 0.52) % 1;
        hudCtx.strokeStyle = signalHex;
        hudCtx.globalAlpha = 0.44 * (1 - p5);
        hudCtx.lineWidth = 1.4;
        hudCtx.beginPath();
        hudCtx.arc(cx, cy, 11 + p5 * 22, 0, Math.PI * 2);
        hudCtx.stroke();
        hudCtx.globalAlpha = 1;
      }

      if (!reducedMotion && hzVisible && viewMode === 'wasm') {
        hzRaf = requestAnimationFrame(renderHzOnce);
      }
    }

    function scheduleHz() {
      if (!hzRaf && hzVisible && hzShell && (hzShell.getAttribute('data-hz-mode') || 'wasm') === 'wasm') {
        hzRaf = requestAnimationFrame(renderHzOnce);
      }
    }

    var visIo = null;
    if ('IntersectionObserver' in window) {
      visIo = new IntersectionObserver(function(entries){
        entries.forEach(function(en){
          if (en.target === canvas) {
            ringVisible = en.isIntersecting;
            if (ringVisible) scheduleRing();
          } else if (en.target === bifCanvas) {
            bifVisible = en.isIntersecting;
            if (bifVisible) scheduleBif();
          } else if (en.target === hzHud) {
            hzVisible = en.isIntersecting;
            if (hzVisible) scheduleHz();
          }
        });
      }, { threshold: 0.02 });
      visIo.observe(canvas);
      if (bifCanvas) visIo.observe(bifCanvas);
      if (hzHud) visIo.observe(hzHud);
    }

    function onResize() { resize(); resizeBif(); resizeHz(); }
    function onTheme() { scheduleRing(); scheduleBif(); renderHzOnce(); }
    function onHzChange() { renderHzOnce(); }
    window.addEventListener('resize', onResize);
    window.addEventListener('orientationchange', onResize);
    var resObs = null;
    if ('ResizeObserver' in window) {
      resObs = new ResizeObserver(function(){ onResize(); });
      resObs.observe(canvas);
      if (bifCanvas) resObs.observe(bifCanvas);
      if (hzHud) resObs.observe(hzHud);
    }
    window.addEventListener('nhl-theme-change', onTheme);
    window.addEventListener('nhl-horizon-change', onHzChange);
    if (document.fonts && document.fonts.ready) {
      document.fonts.ready.then(function(){ scheduleRing(); scheduleBif(); scheduleHz(); });
    }

    cleanupActive = function() {
      if (introTimer) { clearTimeout(introTimer); introTimer = 0; }
      if (ringRaf) { cancelAnimationFrame(ringRaf); ringRaf = 0; }
      if (bifRaf) { cancelAnimationFrame(bifRaf); bifRaf = 0; }
      if (hzRaf) { cancelAnimationFrame(hzRaf); hzRaf = 0; }
      if (visIo) visIo.disconnect();
      if (resObs) resObs.disconnect();
      window.removeEventListener('resize', onResize);
      window.removeEventListener('orientationchange', onResize);
      window.removeEventListener('nhl-theme-change', onTheme);
      window.removeEventListener('nhl-horizon-change', onHzChange);
    };

    resize();
    resizeBif();
    resizeHz();
    selectSector(2, false);
    syncGateHud();
    renderRingOnce();
    renderBifOnce();
    renderHzOnce();
    loadWasmKernel();
  }

  window.__NHL_INIT_INSTRUMENTS__ = initInstruments;

  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', initInstruments);
  } else {
    initInstruments();
  }
})();

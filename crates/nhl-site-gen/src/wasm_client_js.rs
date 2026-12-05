// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! External Strict-CSP Rehoboam Ring WASM client composer (`assets/js/rehoboam.js`).

use crate::bifurcation_js::BIFURCATION_ENGINE_JS;
use crate::horizons_canvas_js::HORIZONS_CANVAS_JS;
use crate::ssot::build_rehoboam_dict_js;

pub fn build_rehoboam_client_js() -> String {
    let dict_js = build_rehoboam_dict_js();
    let mut out = String::with_capacity(
        REHOBOAM_HEAD_JS.len()
            + dict_js.len()
            + REHOBOAM_RING_JS.len()
            + BIFURCATION_ENGINE_JS.len()
            + HORIZONS_CANVAS_JS.len()
            + REHOBOAM_TAIL_JS.len()
            + 8,
    );
    out.push_str(REHOBOAM_HEAD_JS);
    out.push_str(&dict_js);
    out.push_str(REHOBOAM_RING_JS);
    out.push('\n');
    out.push_str(BIFURCATION_ENGINE_JS);
    out.push('\n');
    out.push_str(HORIZONS_CANVAS_JS);
    out.push('\n');
    out.push_str(REHOBOAM_TAIL_JS);
    out
}

const REHOBOAM_HEAD_JS: &str = r##"(function(){
  var wasmExports = null;
  var cleanupActive = null;

"##;

const REHOBOAM_RING_JS: &str = r##"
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
"##;

const REHOBOAM_TAIL_JS: &str = r##"    var visIo = null;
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
"##;

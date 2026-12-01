// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Section 06 Zero-Warp Precision Vector HUD Overlay (`#hz-hud-canvas`).
//!
//! Keeps all four Studio Ink Plates (`Horse`, `Bison`, `Eagle`, `Fly`) 100% motionless and
//! pixel-pristine (`0.00px` distortion), while animating subtle concentric vernier rings,
//! crimson anchor pulses, containment shockwaves, orbital solar satellites, and reticle scans.

pub const HORIZONS_CANVAS_JS: &str = r##"    var hzHud = document.getElementById('hz-hud-canvas');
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
"##;

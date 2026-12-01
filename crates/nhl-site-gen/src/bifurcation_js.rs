// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! Bifurcation divergence gate canvas segment with continuous 60 FPS zero-click storytelling.

pub const BIFURCATION_ENGINE_JS: &str = r##"    var bifCanvas = document.getElementById('bifurcation-canvas');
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
"##;

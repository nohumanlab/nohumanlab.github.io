// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! External Strict-CSP theme toggle, copy-to-clipboard, and anchor-safe scroll-reveal script (`assets/js/theme.js`).

pub const THEME_AND_REVEAL_JS: &str = r##"(function(){
  var root = document.documentElement;
  root.classList.add('js-ready');
  var saved = null;
  try { saved = localStorage.getItem('nhl-theme'); } catch (e) {}
  if (saved === 'light' || saved === 'dark') {
    root.setAttribute('data-theme', saved);
  } else if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
    root.setAttribute('data-theme', 'dark');
  }

  function syncThemeMeta() {
    var m = document.querySelector('meta[name="theme-color"]');
    if (m) m.setAttribute('content', root.getAttribute('data-theme') === 'dark' ? '#080808' : '#ffffff');
  }
  syncThemeMeta();

  function animateValue(el) {
    var target = parseFloat(el.getAttribute('data-count-target') || '0');
    var prefix = el.getAttribute('data-count-prefix') || '';
    var suffix = el.getAttribute('data-count-suffix') || '';
    var decimals = parseInt(el.getAttribute('data-count-decimals') || '1', 10);
    var start = performance.now();
    function tick(now) {
      var p = Math.max(0, Math.min(1, (now - start) / 800));
      var ease = 1 - Math.pow(1 - p, 4);
      el.textContent = prefix + (target * ease).toFixed(decimals) + suffix;
      if (p < 1) requestAnimationFrame(tick);
    }
    requestAnimationFrame(tick);
  }

  function showReveal(el) {
    if (el.classList.contains('is-visible')) return;
    el.classList.add('is-visible');
    var countEl = el.querySelector('[data-count-target]');
    if (countEl && !countEl.getAttribute('data-counted')) {
      countEl.setAttribute('data-counted', '1');
      animateValue(countEl);
    }
  }

  function bindReveals() {
    var revealEls = document.querySelectorAll('[data-reveal]');
    function revealUpToViewport() {
      var cutoff = window.innerHeight * 1.08;
      revealEls.forEach(function(el){
        if (el.getBoundingClientRect().top <= cutoff) showReveal(el);
      });
    }
    if ('IntersectionObserver' in window && revealEls.length > 0) {
      var io = new IntersectionObserver(function(entries){
        entries.forEach(function(entry){
          if (entry.isIntersecting) {
            showReveal(entry.target);
            io.unobserve(entry.target);
          }
        });
      }, { threshold: 0.02, rootMargin: '0px 0px 80px 0px' });
      revealEls.forEach(function(el){ io.observe(el); });
      revealUpToViewport();
      window.addEventListener('hashchange', function(){ setTimeout(revealUpToViewport, 60); });
      window.addEventListener('scroll', revealUpToViewport, { passive: true });
    } else {
      revealEls.forEach(showReveal);
    }
  }

  function initTerminalCreeds() {
    var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    if (reduced) return;
    var els = document.querySelectorAll('[data-terminal-creed]');
    els.forEach(function(el){
      var live = el.querySelector('.creed-live');
      if (!live) return;
      var lead = el.getAttribute('data-lead') || '';
      var strongTxt = el.getAttribute('data-strong') || '';
      var started = false;

      function runTyping() {
        if (el._nhlTermTimer) { clearTimeout(el._nhlTermTimer); el._nhlTermTimer = 0; }
        el.classList.add('is-terminal-active');
        live.textContent = '';

        var promptEl = document.createElement('span');
        promptEl.className = 'creed-prompt';
        promptEl.textContent = '> ';
        var leadNode = document.createTextNode('');
        var spaceNode = document.createTextNode(' ');
        var strongEl = document.createElement('strong');
        var caret = document.createElement('span');
        caret.className = 'term-cursor';

        live.appendChild(promptEl);
        live.appendChild(leadNode);
        live.appendChild(caret);

        var idx = 0;
        function typeLead() {
          if (idx < lead.length) {
            idx += 1;
            leadNode.nodeValue = lead.slice(0, idx);
            var delay = 24 + ((idx * 17) % 19);
            el._nhlTermTimer = setTimeout(typeLead, delay);
          } else {
            caret.classList.add('is-blinking');
            el._nhlTermTimer = setTimeout(function(){
              caret.classList.remove('is-blinking');
              live.removeChild(caret);
              live.appendChild(spaceNode);
              live.appendChild(strongEl);
              strongEl.appendChild(caret);
              var sIdx = 0;
              var strongNode = document.createTextNode('');
              strongEl.insertBefore(strongNode, caret);
              function typeStrong() {
                if (sIdx < strongTxt.length) {
                  sIdx += 1;
                  strongNode.nodeValue = strongTxt.slice(0, sIdx);
                  var sDelay = 36 + ((sIdx * 13) % 18);
                  el._nhlTermTimer = setTimeout(typeStrong, sDelay);
                } else {
                  caret.classList.add('is-blinking');
                  el._nhlTermTimer = 0;
                }
              }
              typeStrong();
            }, 260);
          }
        }
        el._nhlTermTimer = setTimeout(typeLead, 160);
      }

      if (!el.getAttribute('data-term-bound')) {
        el.setAttribute('data-term-bound', '1');
        el.addEventListener('click', runTyping);
      }

      if (el.getAttribute('data-terminal-trigger') === 'view' && 'IntersectionObserver' in window) {
        var tio = new IntersectionObserver(function(entries){
          entries.forEach(function(entry){
            if (entry.isIntersecting && !started) {
              started = true;
              tio.unobserve(el);
              runTyping();
            }
          });
        }, { threshold: 0.35 });
        tio.observe(el);
      } else {
        started = true;
        runTyping();
      }
    });
  }

  var cleanupHorizons = null;

  function initHorizonsConsole() {
    if (cleanupHorizons) { cleanupHorizons(); cleanupHorizons = null; }
    var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    document.querySelectorAll('[data-horizons-console]').forEach(function(shell){
      if (shell.getAttribute('data-hz-bound')) return;
      shell.setAttribute('data-hz-bound', '1');
      var tabs = Array.prototype.slice.call(shell.querySelectorAll('[data-hz-tab]'));
      var tabsWrap = shell.querySelector('.hz-tabs');
      var plates = Array.prototype.slice.call(shell.querySelectorAll('[data-hz-plate]'));
      var panels = Array.prototype.slice.call(shell.querySelectorAll('[data-hz-panel]'));
      var panelsWrap = shell.querySelector('.hz-panels');
      var autoBtn = shell.querySelector('[data-hz-autoplay]');
      var storyBar = shell.querySelector('#hz-story-bar');
      var storyCtx = storyBar ? storyBar.getContext('2d') : null;
      var codeLabel = shell.querySelector('[data-hz-stage-code]');
      var typeTimer = 0, storyRaf = 0;
      var activeIdx = 0;
      var autoPlaying = !reduced;
      var inView = false, hoverHold = false, firstEntered = false;
      var elapsedMs = 0, lastTs = 0;

      function chapterDuration(idx) {
        return idx === 4 ? 11800 : 9600;
      }

      function syncAutoBtn() {
        shell.setAttribute('data-hz-mode', autoPlaying ? 'wasm' : 'plate');
        if (!autoBtn) return;
        var pauseLbl = autoBtn.getAttribute('data-lbl-pause') || 'Pause';
        var playLbl = autoBtn.getAttribute('data-lbl-play') || 'Play';
        autoBtn.classList.toggle('is-playing', autoPlaying);
        autoBtn.setAttribute('aria-pressed', autoPlaying ? 'true' : 'false');
        autoBtn.textContent = autoPlaying ? pauseLbl : playLbl;
      }

      function drawStoryBar(prog) {
        if (!storyBar || !storyCtx) return;
        var w = storyBar.clientWidth, h = storyBar.clientHeight || 3;
        if (!w) return;
        var dpr = Math.min(window.devicePixelRatio || 1, 2);
        var tw = Math.max(1, Math.floor(w * dpr)), th = Math.max(1, Math.floor(h * dpr));
        if (storyBar.width !== tw || storyBar.height !== th) {
          storyBar.width = tw;
          storyBar.height = th;
        }
        storyCtx.setTransform(dpr, 0, 0, dpr, 0, 0);
        storyCtx.clearRect(0, 0, w, h);

        var isDark = root.getAttribute('data-theme') === 'dark';
        var inkRgb = isDark ? '245, 245, 243' : '10, 10, 10';
        var sigHex = isDark ? '#ef4444' : '#b91c1c';
        var n = tabs.length || 5;
        var gap = 4;
        var segW = (w - gap * (n - 1)) / n;

        for (var i = 0; i < n; i++) {
          var sx = i * (segW + gap);
          storyCtx.fillStyle = 'rgba(' + inkRgb + ',' + (i < activeIdx ? 0.34 : 0.10) + ')';
          storyCtx.fillRect(sx, 0, segW, h);
          if (i === activeIdx) {
            storyCtx.fillStyle = sigHex;
            storyCtx.fillRect(sx, 0, Math.max(2, segW * Math.min(1, Math.max(0, prog))), h);
          }
        }
      }

      function stepStory(now) {
        storyRaf = 0;
        if (!autoPlaying || !inView) { lastTs = 0; return; }
        if (!lastTs) lastTs = now;
        var dt = Math.min(100, Math.max(0, now - lastTs));
        lastTs = now;
        if (!hoverHold) {
          elapsedMs += dt;
        }
        var dur = chapterDuration(activeIdx);
        var prog = Math.min(1, elapsedMs / dur);
        shell.setAttribute('data-story-p', prog.toFixed(4));
        drawStoryBar(prog);

        if (elapsedMs >= dur) {
          elapsedMs = 0;
          activate((activeIdx + 1) % tabs.length, true, false);
        }
        storyRaf = requestAnimationFrame(stepStory);
      }

      function scheduleStory() {
        if (!storyRaf && autoPlaying && inView) {
          lastTs = 0;
          storyRaf = requestAnimationFrame(stepStory);
        }
      }

      function warmImages() {
        shell.querySelectorAll('.hz-plate img').forEach(function(im){
          if (im.getAttribute('loading') === 'lazy') im.setAttribute('loading', 'eager');
        });
      }

      function syncPanels(idx) {
        panels.forEach(function(pn, i){
          var on = i === idx;
          pn.classList.toggle('is-active', on);
          pn.setAttribute('aria-hidden', on ? 'false' : 'true');
          if (on) { pn.removeAttribute('hidden'); } else { pn.setAttribute('hidden', ''); }
        });
      }

      syncPanels(activeIdx);
      syncAutoBtn();
      if (autoBtn) {
        autoBtn.addEventListener('click', function(){
          autoPlaying = !autoPlaying;
          syncAutoBtn();
          window.dispatchEvent(new CustomEvent('nhl-horizon-change', { detail: activeIdx }));
          if (autoPlaying) {
            scheduleStory();
          } else {
            if (storyRaf) { cancelAnimationFrame(storyRaf); storyRaf = 0; }
            drawStoryBar(elapsedMs / chapterDuration(activeIdx));
          }
        });
      }

      if (panelsWrap) {
        panelsWrap.addEventListener('mouseenter', function(){ hoverHold = true; });
        panelsWrap.addEventListener('mouseleave', function(){ hoverHold = false; lastTs = 0; });
        panelsWrap.addEventListener('focusin', function(){ hoverHold = true; });
        panelsWrap.addEventListener('focusout', function(){ hoverHold = false; lastTs = 0; });
      }

      function typePanel(panel) {
        if (typeTimer) { clearTimeout(typeTimer); typeTimer = 0; }
        var target = panel ? panel.querySelector('[data-hz-quote]') : null;
        if (!target) return;
        var raw = target.getAttribute('data-hz-quote') || '';
        var isPre = target.tagName === 'PRE';
        var full = isPre ? raw : ('\u201C' + raw + '\u201D');
        if (reduced) {
          target.textContent = full;
          return;
        }
        target.textContent = '';
        var txtNode = document.createTextNode('');
        var cur = document.createElement('span');
        cur.className = 'term-cursor';
        target.appendChild(txtNode);
        target.appendChild(cur);
        var pos = 0;
        function tick() {
          if (pos < full.length) {
            pos += 1;
            txtNode.nodeValue = full.slice(0, pos);
            typeTimer = setTimeout(tick, isPre ? 16 : 14);
          } else {
            cur.classList.add('is-blinking');
            typeTimer = 0;
          }
        }
        tick();
      }

      function activate(idx, doType, moveFocus) {
        activeIdx = idx;
        elapsedMs = 0;
        shell.setAttribute('data-active-hz', String(idx));
        shell.setAttribute('data-story-p', '0');
        tabs.forEach(function(t, i){
          var on = i === idx;
          t.classList.toggle('is-active', on);
          t.setAttribute('aria-selected', on ? 'true' : 'false');
          t.setAttribute('tabindex', on ? '0' : '-1');
          if (on) {
            if (codeLabel) codeLabel.textContent = t.getAttribute('data-plate-code') || '';
            if (moveFocus) t.focus();
            if (tabsWrap && tabsWrap.scrollWidth > tabsWrap.clientWidth + 4) {
              var targetLeft = t.offsetLeft - (tabsWrap.clientWidth - t.offsetWidth) * 0.5;
              tabsWrap.scrollTo({ left: Math.max(0, targetLeft), behavior: reduced ? 'auto' : 'smooth' });
            }
          }
        });
        plates.forEach(function(p, i){
          p.classList.toggle('is-active', i === idx);
        });
        syncPanels(idx);
        drawStoryBar(0);
        window.dispatchEvent(new CustomEvent('nhl-horizon-change', { detail: idx }));
        if (doType) typePanel(panels[idx]);
      }

      tabs.forEach(function(tab, i){
        tab.addEventListener('click', function(){ activate(i, true, false); scheduleStory(); });
        tab.addEventListener('keydown', function(e){
          if (e.key === 'ArrowRight') { e.preventDefault(); activate((i + 1) % tabs.length, true, true); scheduleStory(); }
          else if (e.key === 'ArrowLeft') { e.preventDefault(); activate((i + tabs.length - 1) % tabs.length, true, true); scheduleStory(); }
          else if (e.key === 'Home') { e.preventDefault(); activate(0, true, true); scheduleStory(); }
          else if (e.key === 'End') { e.preventDefault(); activate(tabs.length - 1, true, true); scheduleStory(); }
        });
      });

      shell.querySelectorAll('[data-hz-goto]').forEach(function(btn){
        btn.addEventListener('click', function(){
          var next = parseInt(btn.getAttribute('data-hz-goto') || '0', 10);
          if (!isNaN(next) && next >= 0 && next < tabs.length) {
            activate(next, true, false);
            scheduleStory();
          }
        });
      });

      var hzTouchX = 0, hzTouchY = 0, hzSkipSwipe = false;
      shell.addEventListener('touchstart', function(e){
        if (!e.touches || e.touches.length !== 1) return;
        hzSkipSwipe = Boolean(e.target && e.target.closest && e.target.closest('.hz-tabs'));
        hzTouchX = e.touches[0].clientX;
        hzTouchY = e.touches[0].clientY;
      }, { passive: true });
      shell.addEventListener('touchend', function(e){
        if (hzSkipSwipe || !e.changedTouches || e.changedTouches.length !== 1) return;
        var dx = e.changedTouches[0].clientX - hzTouchX;
        var dy = e.changedTouches[0].clientY - hzTouchY;
        if (Math.abs(dx) > 44 && Math.abs(dx) > Math.abs(dy) * 1.4) {
          var step = dx < 0 ? 1 : -1;
          activate((activeIdx + step + tabs.length) % tabs.length, true, false);
          scheduleStory();
        }
      }, { passive: true });

      var storyIo = null;
      if ('IntersectionObserver' in window) {
        storyIo = new IntersectionObserver(function(entries){
          entries.forEach(function(en){
            inView = en.isIntersecting;
            if (inView) {
              warmImages();
              if (!firstEntered) {
                firstEntered = true;
                if (!reduced) typePanel(panels[activeIdx]);
              }
              drawStoryBar(elapsedMs / chapterDuration(activeIdx));
              scheduleStory();
            } else if (storyRaf) {
              cancelAnimationFrame(storyRaf);
              storyRaf = 0;
            }
          });
        }, { threshold: 0.20 });
        storyIo.observe(shell);
      } else {
        inView = true;
        warmImages();
        drawStoryBar(0);
        scheduleStory();
      }

      function redrawBar() { drawStoryBar(elapsedMs / chapterDuration(activeIdx)); }
      window.addEventListener('resize', redrawBar);
      window.addEventListener('nhl-theme-change', redrawBar);
      drawStoryBar(0);

      cleanupHorizons = function() {
        if (typeTimer) { clearTimeout(typeTimer); typeTimer = 0; }
        if (storyRaf) { cancelAnimationFrame(storyRaf); storyRaf = 0; }
        if (storyIo) storyIo.disconnect();
        window.removeEventListener('resize', redrawBar);
        window.removeEventListener('nhl-theme-change', redrawBar);
      };
    });
  }

  window.__NHL_BIND_REVEALS__ = bindReveals;
  window.__NHL_INIT_TERMINAL__ = initTerminalCreeds;
  window.__NHL_INIT_HORIZONS__ = initHorizonsConsole;

  document.addEventListener('DOMContentLoaded', function(){
    var tbtn = document.getElementById('theme-toggle');
    function syncThemeAria() {
      syncThemeMeta();
      if (!tbtn) return;
      var isDark = (root.getAttribute('data-theme') || 'light') === 'dark';
      tbtn.setAttribute('aria-pressed', isDark ? 'true' : 'false');
    }
    syncThemeAria();
    if (tbtn) {
      tbtn.addEventListener('click', function(){
        var cur = root.getAttribute('data-theme') || 'light';
        var next = cur === 'dark' ? 'light' : 'dark';
        root.setAttribute('data-theme', next);
        syncThemeAria();
        try { localStorage.setItem('nhl-theme', next); } catch (e) {}
        window.dispatchEvent(new CustomEvent('nhl-theme-change', { detail: next }));
      });
    }
    if (window.matchMedia) {
      var mq = window.matchMedia('(prefers-color-scheme: dark)');
      if (mq.addEventListener) {
        mq.addEventListener('change', function(ev){
          var pinned = null;
          try { pinned = localStorage.getItem('nhl-theme'); } catch (e) {}
          if (pinned === 'light' || pinned === 'dark') return;
          var autoNext = ev.matches ? 'dark' : 'light';
          root.setAttribute('data-theme', autoNext);
          syncThemeAria();
          window.dispatchEvent(new CustomEvent('nhl-theme-change', { detail: autoNext }));
        });
      }
    }

    document.querySelectorAll('[data-copy]').forEach(function(btn){
      btn.addEventListener('click', function(){
        var scope = (btn.closest && btn.closest('.cite-block, .code-block')) || btn.parentElement;
        var code = scope ? scope.querySelector('code') : null;
        if (code && navigator.clipboard && navigator.clipboard.writeText) {
          var prev = btn.getAttribute('data-copy-label') || btn.textContent;
          btn.setAttribute('data-copy-label', prev);
          var done = function(){
            btn.textContent = 'COPIED';
            if (btn._nhlCopyTimer) clearTimeout(btn._nhlCopyTimer);
            btn._nhlCopyTimer = setTimeout(function(){ btn.textContent = prev; btn._nhlCopyTimer = 0; }, 1400);
          };
          var p = navigator.clipboard.writeText(code.innerText);
          if (p && p.then) { p.then(done, function(){}); } else { done(); }
        }
      });
    });

    bindReveals();
    initTerminalCreeds();
    initHorizonsConsole();
  });
})();
"##;

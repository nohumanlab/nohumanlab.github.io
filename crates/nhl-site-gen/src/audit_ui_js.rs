// Copyright 2026 nohumanlab. SPDX-License-Identifier: Apache-2.0
//! External Strict-CSP interactive controls for `/audit/`, `/th/audit/`, and `/zh/audit/`
//! (`assets/js/audit-ui.js`). Theme toggling is handled by `/assets/js/theme.js`.

pub const AUDIT_UI_JS: &str = r##"(function () {
  function initHeroReceiptModes() {
    var container = document.querySelector('[data-receipt-modes]');
    if (!container) return;
    var buttons = Array.prototype.slice.call(container.querySelectorAll('[data-receipt-target]'));
    var panes = Array.prototype.slice.call(document.querySelectorAll('[data-receipt-pane]'));

    function activate(target) {
      buttons.forEach(function (btn) {
        var on = btn.getAttribute('data-receipt-target') === target;
        btn.classList.toggle('is-active', on);
        btn.setAttribute('aria-pressed', on ? 'true' : 'false');
      });
      panes.forEach(function (pane) {
        var on = pane.getAttribute('data-receipt-pane') === target;
        if (on) {
          pane.removeAttribute('hidden');
        } else {
          pane.setAttribute('hidden', '');
        }
      });
    }

    buttons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        activate(btn.getAttribute('data-receipt-target'));
      });
    });
  }

  function initScopeTabs() {
    var shell = document.querySelector('[data-scope-console]');
    if (!shell) return;
    var tabs = Array.prototype.slice.call(shell.querySelectorAll('[role="tab"]'));
    var panels = Array.prototype.slice.call(shell.querySelectorAll('[role="tabpanel"]'));

    function activate(idx, moveFocus) {
      tabs.forEach(function (tab, i) {
        var on = i === idx;
        tab.classList.toggle('is-active', on);
        tab.setAttribute('aria-selected', on ? 'true' : 'false');
        tab.setAttribute('tabindex', on ? '0' : '-1');
        if (on && moveFocus) {
          tab.focus();
        }
      });
      panels.forEach(function (panel, i) {
        if (i === idx) {
          panel.removeAttribute('hidden');
        } else {
          panel.setAttribute('hidden', '');
        }
      });
    }

    tabs.forEach(function (tab, idx) {
      tab.addEventListener('click', function () {
        activate(idx, false);
      });
      tab.addEventListener('keydown', function (e) {
        if (e.key === 'ArrowRight') {
          e.preventDefault();
          activate((idx + 1) % tabs.length, true);
        } else if (e.key === 'ArrowLeft') {
          e.preventDefault();
          activate((idx + tabs.length - 1) % tabs.length, true);
        } else if (e.key === 'Home') {
          e.preventDefault();
          activate(0, true);
        } else if (e.key === 'End') {
          e.preventDefault();
          activate(tabs.length - 1, true);
        }
      });
    });
  }

  function initShowcaseFilter() {
    var strip = document.querySelector('[data-showcase-filters]');
    var table = document.getElementById('showcase-table');
    if (!strip || !table) return;
    var buttons = Array.prototype.slice.call(strip.querySelectorAll('[data-filter-plane]'));
    var rows = Array.prototype.slice.call(table.querySelectorAll('tbody tr[data-plane]'));

    function applyFilter(plane) {
      buttons.forEach(function (btn) {
        var on = btn.getAttribute('data-filter-plane') === plane;
        btn.classList.toggle('is-active', on);
        btn.setAttribute('aria-pressed', on ? 'true' : 'false');
      });
      rows.forEach(function (row) {
        var match = plane === 'all' || row.getAttribute('data-plane') === plane;
        if (match) {
          row.removeAttribute('hidden');
        } else {
          row.setAttribute('hidden', '');
        }
      });
    }

    buttons.forEach(function (btn) {
      btn.addEventListener('click', function () {
        applyFilter(btn.getAttribute('data-filter-plane'));
      });
    });
  }

  document.addEventListener('DOMContentLoaded', function () {
    initHeroReceiptModes();
    initScopeTabs();
    initShowcaseFilter();
  });
})();
"##;

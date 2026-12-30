(function () {
  const REPO = 'sobhanrajabi31/NeTracker';
  const RELEASE_BASE = `https://github.com/${REPO}/releases/latest/download/`;

  // ---------- Theme Toggle ----------
  const themeBtn = document.getElementById('theme-toggle');
  const themeLabel = document.getElementById('theme-label');
  const metaTheme = document.getElementById('meta-theme-color');

  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    if (themeLabel) themeLabel.textContent = theme === 'dark' ? 'Light' : 'Dark';
    if (metaTheme) metaTheme.setAttribute('content', theme === 'light' ? '#F5F7F6' : '#0D1012');
    try { localStorage.setItem('netracker_theme', theme); } catch (_) {}
  }

  const currentTheme = document.documentElement.getAttribute('data-theme') || 'dark';
  applyTheme(currentTheme);

  if (themeBtn) {
    themeBtn.addEventListener('click', () => {
      const next = document.documentElement.getAttribute('data-theme') === 'dark' ? 'light' : 'dark';
      applyTheme(next);
      drawChart();
    });
  }

  // ---------- Toast ----------
  const toastEl = document.getElementById('toast');
  let toastTimer = null;
  function showToast(msg) {
    if (!toastEl) return;
    toastEl.textContent = msg;
    toastEl.classList.add('show');
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => toastEl.classList.remove('show'), 2000);
  }

  // ---------- Copy Buttons ----------
  document.querySelectorAll('.copy-btn').forEach(btn => {
    btn.addEventListener('click', () => {
      const targetId = btn.getAttribute('data-copy-target');
      const el = targetId ? document.getElementById(targetId) : null;
      if (!el) return;
      const text = el.textContent.trim();
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text)
          .then(() => showToast('Copied to clipboard'))
          .catch(() => showToast('Copy failed'));
      }
    });
  });

  // ---------- OS Detection & Install Tabs ----------
  function detectOS() {
    const ua = (navigator.userAgent || '').toLowerCase();
    const plat = (navigator.platform || '').toLowerCase();
    if (ua.includes('win') || plat.includes('win')) return 'windows';
    if (ua.includes('mac') || plat.includes('mac')) return 'macos';
    if (ua.includes('linux') || plat.includes('linux')) return 'linux';
    return 'windows';
  }

  const detectedOs = detectOS();
  const tabs = Array.from(document.querySelectorAll('.tab'));
  const panels = Array.from(document.querySelectorAll('.tab-panel'));

  function selectTab(os) {
    tabs.forEach(t => {
      const active = t.dataset.os === os;
      t.classList.toggle('active', active);
      t.setAttribute('aria-selected', String(active));
    });
    panels.forEach(p => {
      const active = p.id === `panel-${os}`;
      p.classList.toggle('active', active);
      p.hidden = !active;
    });
  }

  tabs.forEach((tab, idx) => {
    tab.addEventListener('click', () => selectTab(tab.dataset.os));
    tab.addEventListener('keydown', e => {
      if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
        e.preventDefault();
        const nextIdx = e.key === 'ArrowRight'
          ? (idx + 1) % tabs.length
          : (idx - 1 + tabs.length) % tabs.length;
        tabs[nextIdx].focus();
        selectTab(tabs[nextIdx].dataset.os);
      }
    });
  });

  selectTab(detectedOs);

  const primaryCta = document.getElementById('primary-download');
  const primaryLabel = document.getElementById('primary-download-label');
  const assetMap = {
    'windows': { file: 'NeTracker-Windows-x64.zip', label: 'Windows' },
    'linux': { file: 'NeTracker-Linux-x64.tar.gz', label: 'Linux' },
    'macos-arm64': { file: 'NeTracker-macOS-ARM64.zip', label: 'macOS (ARM64)' },
    'macos-intel': { file: 'NeTracker-macOS-Intel.zip', label: 'macOS (Intel)' }
  };

  function wireDownloadLinks(versionTag) {
    const base = versionTag
      ? `https://github.com/${REPO}/releases/download/${versionTag}/`
      : RELEASE_BASE;

    document.querySelectorAll('[data-asset]').forEach(a => {
      const info = assetMap[a.getAttribute('data-asset')];
      if (info) a.href = base + info.file;
    });

    const primaryKey = detectedOs === 'macos' ? 'macos-arm64' : detectedOs;
    const primaryInfo = assetMap[primaryKey] || assetMap.windows;
    if (primaryCta) primaryCta.href = base + primaryInfo.file;
    if (primaryLabel) {
      const vText = versionTag ? ` ${versionTag}` : '';
      primaryLabel.textContent = `Download for ${primaryInfo.label}${vText}`;
    }
    const verEl = document.getElementById('hero-version-tag');
    if (verEl && versionTag) verEl.textContent = versionTag;
  }

  wireDownloadLinks(document.getElementById('hero-version-tag')?.textContent?.trim() || '');

  // Optional live refresh of latest official tag (cached per session)
  try {
    const cacheKey = 'netracker_latest_release';
    const cached = sessionStorage.getItem(cacheKey);
    if (cached) {
      wireDownloadLinks(cached);
    } else {
      fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
        headers: { 'Accept': 'application/vnd.github+json' }
      })
        .then(r => (r.ok ? r.json() : null))
        .then(data => {
          if (data && typeof data.tag_name === 'string' && data.tag_name.startsWith('v')) {
            sessionStorage.setItem(cacheKey, data.tag_name);
            wireDownloadLinks(data.tag_name);
          }
        })
        .catch(() => {});
    }
  } catch (_) {}

  // ---------- Interactive Telemetry & Focus Mode Simulator ----------
  const canvas = document.getElementById('telemetry-canvas');
  const ctx = canvas ? canvas.getContext('2d') : null;
  const focusBtn = document.getElementById('sim-focus-btn');
  const modeTag = document.getElementById('sim-mode-tag');
  const rxRateEl = document.getElementById('sim-rx-rate');
  const txRateEl = document.getElementById('sim-tx-rate');
  const pingEl = document.getElementById('sim-ping');
  const peakEl = document.getElementById('sim-peak');

  const tagWu = document.getElementById('tag-wu');
  const rateWu = document.getElementById('rate-wu');
  const tagOd = document.getElementById('tag-onedrive');
  const rateOd = document.getElementById('rate-onedrive');
  const rateCs2 = document.getElementById('rate-cs2');
  const rateDiscord = document.getElementById('rate-discord');

  const SAMPLES = 60;
  let focusOn = false;
  let rxHistory = [];
  let txHistory = [];
  for (let i = 0; i < SAMPLES; i++) {
    rxHistory.push(3.6 + Math.sin(i * 0.45) * 1.1 + Math.random() * 0.9);
    txHistory.push(0.55 + Math.cos(i * 0.35) * 0.18 + Math.random() * 0.16);
  }

  function formatRate(mbps) {
    if (mbps <= 0.0005) return '0 B/s';
    if (mbps < 1) return `${Math.round(mbps * 1024)} KB/s`;
    return `${mbps.toFixed(1)} MB/s`;
  }

  function updateAppRows(cs2, disc, wu, od) {
    if (rateCs2) rateCs2.textContent = formatRate(cs2);
    if (rateDiscord) rateDiscord.textContent = formatRate(disc);
    if (rateWu) {
      rateWu.textContent = formatRate(wu);
      rateWu.classList.toggle('muted', focusOn);
    }
    if (rateOd) {
      rateOd.textContent = formatRate(od);
      rateOd.classList.toggle('muted', focusOn);
    }
    if (tagWu) {
      tagWu.textContent = focusOn ? 'Blocked by WFP' : 'Background';
      tagWu.className = focusOn ? 'sim-app-tag blocked' : 'sim-app-tag bg';
    }
    if (tagOd) {
      tagOd.textContent = focusOn ? 'Blocked by WFP' : 'Background';
      tagOd.className = focusOn ? 'sim-app-tag blocked' : 'sim-app-tag bg';
    }
    if (modeTag) {
      modeTag.textContent = focusOn ? 'Focus active' : 'Live monitor';
      modeTag.classList.toggle('focused', focusOn);
    }
  }

  function stepTelemetry() {
    const cs2 = 0.12 + Math.random() * 0.06;
    const disc = 0.07 + Math.random() * 0.04;
    const wu = focusOn ? 0 : (2.4 + Math.random() * 1.8);
    const od = focusOn ? 0 : (0.9 + Math.random() * 0.9);
    const rx = cs2 + disc + wu + od;
    const tx = focusOn ? (0.14 + Math.random() * 0.05) : (0.48 + Math.random() * 0.3);
    const ping = focusOn ? Math.round(25 + Math.random() * 5) : Math.round(115 + Math.random() * 55);

    rxHistory.push(rx);
    txHistory.push(tx);
    if (rxHistory.length > SAMPLES) rxHistory.shift();
    if (txHistory.length > SAMPLES) txHistory.shift();

    const peak = Math.max(...rxHistory, ...txHistory, 0.5);
    if (rxRateEl) rxRateEl.textContent = formatRate(rx);
    if (txRateEl) txRateEl.textContent = formatRate(tx);
    if (pingEl) {
      pingEl.textContent = `${ping} ms`;
      pingEl.style.color = focusOn ? 'var(--green)' : 'var(--danger)';
    }
    if (peakEl) peakEl.textContent = `Peak ${formatRate(peak)}`;
    updateAppRows(cs2, disc, wu, od);
    drawChart();
  }

  function drawChart() {
    if (!canvas || !ctx) return;
    const rect = canvas.getBoundingClientRect();
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = Math.max(240, Math.round(rect.width));
    const h = Math.max(120, Math.round(rect.height || 140));

    if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
      canvas.width = w * dpr;
      canvas.height = h * dpr;
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    const styles = getComputedStyle(document.documentElement);
    const green = styles.getPropertyValue('--green').trim();
    const blue = styles.getPropertyValue('--blue').trim();
    const grid = styles.getPropertyValue('--grid-line').trim();

    // Horizontal grid lines
    ctx.strokeStyle = grid;
    ctx.lineWidth = 1;
    for (let i = 1; i <= 3; i++) {
      const y = Math.round((h / 4) * i) + 0.5;
      ctx.beginPath();
      ctx.moveTo(0, y);
      ctx.lineTo(w, y);
      ctx.stroke();
    }

    const maxVal = Math.max(...rxHistory, ...txHistory, 1.0) * 1.15;
    const stepX = w / (SAMPLES - 1);

    function drawSeries(data, color) {
      ctx.beginPath();
      data.forEach((v, i) => {
        const x = i * stepX;
        const y = h - 6 - (v / maxVal) * (h - 14);
        if (i === 0) ctx.moveTo(x, y);
        else ctx.lineTo(x, y);
      });
      ctx.strokeStyle = color;
      ctx.lineWidth = 2;
      ctx.lineJoin = 'round';
      ctx.stroke();
    }

    drawSeries(txHistory, blue);
    drawSeries(rxHistory, green);
  }

  if (focusBtn) {
    focusBtn.addEventListener('click', () => {
      focusOn = !focusOn;
      focusBtn.setAttribute('aria-checked', String(focusOn));
      stepTelemetry();
    });
  }

  drawChart();
  if (pingEl) pingEl.style.color = 'var(--danger)';

  const reducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  if (!reducedMotion) {
    setInterval(() => {
      if (!document.hidden) stepTelemetry();
    }, 950);
  }

  window.addEventListener('resize', drawChart);
})();

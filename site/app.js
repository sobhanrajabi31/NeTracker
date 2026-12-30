(function () {
  const REPO = 'sobhanrajabi31/NeTracker';
  const SKILL_URL = 'https://github.com/sobhanrajabi31/cross-platform-updater-skill';
  const RELEASE_BASE = `https://github.com/${REPO}/releases/latest/download/`;

  // ---------- i18n Dictionary (EN / FA) ----------
  const I18N = {
    en: {
      docTitle: 'NeTracker - See where your data goes',
      navOverview: 'Overview',
      navFocus: 'Focus Mode',
      navInstall: 'Install',
      navSecurity: 'Security',
      langSwitch: 'فارسی',
      themeLight: 'Light',
      themeDark: 'Dark',
      latestLabel: 'Latest official release',
      heroTitle: 'See where your data goes.',
      heroLead: 'A lightweight, privacy-first network monitor built in pure Rust with native Slint UI. Track live per-application traffic on Windows, Linux, and macOS, and shut down silent background downloads while you game with Windows Focus Mode.',
      allReleases: 'All releases',
      metaMit: 'MIT License',
      metaNative: 'No WebView2 or Electron',
      metaZero: 'Zero telemetry',
      simCaption: 'Interactive preview: move your cursor to tilt or toggle Focus Mode to simulate WFP blocking background traffic.',
      previewCaption: 'NeTracker desktop interface in both light and dark modes, rendered natively with Slint 1.9.',
      cap1Title: 'Pure Rust and native Slint UI',
      cap1Body: 'Compiles to a compact standalone binary with no WebView2, WebKitGTK, Electron runtime, or background daemon. Monitoring starts with the window and stops cleanly on exit.',
      cap2Title: 'Per-application traffic attribution',
      cap2Body: 'Reads real-time download and upload counters per executable using native OS backends: Windows ETW, Linux NetHogs, and macOS nettop. History stays strictly local on disk.',
      cap3Title: 'Crash-safe Windows Focus Mode',
      cap3Body: 'Uses dynamic Windows Filtering Platform (WFP) sessions to block non-essential apps so only your active game profile and shared Always Allowed apps can open new connections.',
      cap4Title: 'Signed cross-platform auto-updater',
      cap4Body: `Ships a dual-mode standalone updater verified with Ed25519 signatures and constant-time SHA-256 checksums, plus post-launch health checks with automatic rollback on crash. Built with our open-source <a class="inline-link" href="${SKILL_URL}" target="_blank" rel="noopener">cross-platform-updater-skill</a>.`,
      focusTitle: 'Focus Mode priority tiers',
      focusP1: 'Windows updaters, cloud sync clients, and launchers frequently consume bandwidth silently. Create a profile per game (or auto-scan a game folder to rank every executable top-down by directory depth) and keep voice tools in the shared Always Allowed list.',
      focusP2: 'Every active profile app strictly outranks Always Allowed using RAM-only <code>ActiveStore</code> QoS policies with zero speed throttling.',
      fn1Title: 'New connections only',
      fn1Body: 'WFP blocks new outbound connections. Already-open TCP downloads may continue until closed, so close heavy apps before enabling Focus Mode.',
      fn2Title: 'Outbound QoS scope',
      fn2Body: 'DSCP tagging applies only to upload traffic and helps on WMM Wi-Fi or QoS-capable routers. Inbound shaping requires a signed kernel driver and is outside current scope.',
      fn3Title: 'Automatic crash recovery',
      fn3Body: '<code>FWPM_SESSION_FLAG_DYNAMIC</code>, RAM-only QoS rules, and ETW error 183 recovery restore networking and monitoring immediately after exit or Task Manager kill.',
      tier1Title: 'Active Game Profile',
      tier1Body: 'Highest outbound priority for the currently selected game or app profile.',
      tier2Title: 'Always Allowed Tier',
      tier2Body: 'Shared across every profile for Discord, TeamSpeak, and voice utilities.',
      tier3Title: 'Core Network Services',
      tier3Code: 'Permitted',
      tier3Body: 'Loopback, DNS/DoT, DHCP, ICMPv4/ICMPv6 (Path MTU), and Dnscache stay open so downloads never hang.',
      tier4Title: 'All Other Applications',
      tier4Code: 'Blocked by WFP',
      tier4Body: 'Silent background updaters, sync clients, and Windows Update cannot open new connections.',
      installTitle: 'Install NeTracker',
      winDesc: 'Download and extract the portable archive. No installer or WebView2 runtime is required. Right-click <code>NeTracker.exe</code> and choose <strong>Run as administrator</strong> if ETW monitoring or Focus Mode needs elevation.',
      winDl: 'Download NeTracker-Windows-x64.zip',
      winNote: 'Includes <code>NeTracker.exe</code> and <code>NeTracker-Updater.exe</code>',
      linuxDesc: 'Install <code>nethogs</code> and grant packet-capture capabilities so NeTracker runs without <code>sudo</code>, then extract the archive.',
      linuxDl: 'Download NeTracker-Linux-x64.tar.gz',
      macDesc: 'Builds are ad-hoc signed rather than notarized. Move <code>NeTracker.app</code> into <code>/Applications</code> and clear the Gatekeeper quarantine flag before opening.',
      macArmDl: 'Download Apple Silicon (ARM64)',
      macIntelDl: 'Download Intel (x64)',
      copyBtn: 'Copy',
      copyKey: 'Copy key',
      toastCopied: 'Copied to clipboard',
      toastCopyFail: 'Copy failed',
      thPlatform: 'Platform',
      thBackend: 'Monitoring backend',
      thReqs: 'Requirements',
      thUpdater: 'Auto-updater',
      reqWin: 'Windows 10/11 (Admin for ETW / Focus)',
      reqLinux: '<code>nethogs</code> with <code>cap_net_admin,cap_net_raw</code>',
      reqMac: 'macOS 12+ (clear quarantine flag)',
      updMac: 'Bundled inside <code>.app</code>',
      secTitle: 'Security and privacy guarantees',
      secSub: 'Verifiable on every release',
      sec1Key: 'Data collection',
      sec1Val: 'Zero telemetry, analytics, crash reporting, or cloud sync. All daily usage totals stay in the local user data folder.',
      sec2Key: 'Ed25519 release signing',
      sec2Val: 'Every release ships <code>SHA256SUMS.txt.sig</code> signed in CI and verified against this compiled public key before parsing checksums:',
      sec3Key: 'Local IPC isolation',
      sec3Val: 'Single-instance wake and graceful update handoff use a per-user Windows Named Pipe (<code>SY</code>/<code>BA</code>/<code>IU</code> SDDL) or a <code>0600</code> Unix Domain Socket. No fixed TCP port is opened.',
      sec4Key: 'Token handoff',
      sec4Val: 'The 128-bit per-process <code>exit_for_update</code> token is transmitted over piped <code>stdin</code> (<code>--token-stdin</code>) rather than CLI arguments, keeping it hidden from process lists.',
      sec5Key: 'Rollback lock',
      sec5Val: 'Data compatibility floors are compiled directly into both binaries and stamped in release metadata. No user-editable lock file exists on disk.',
      sec6Key: 'Safe replacement',
      sec6Val: 'Downloads stream in 64 KB chunks with size limits and constant-time SHA-256 verification. Silent updates verify IPC health after launch and automatically roll back on startup crash.',
      sec7Key: 'Updater architecture',
      sec7Val: `Built using our reusable open-source blueprint: <a class="inline-link" href="${SKILL_URL}" target="_blank" rel="noopener">cross-platform-updater-skill</a>.`,
      footSource: 'Source',
      footReleases: 'Releases',
      footChangelog: 'Changelog',
      footUpdaterSkill: 'Updater Skill',
      footLicense: 'License',
      dlFor: (osLabel, tag) => `Download for ${osLabel}${tag ? ' ' + tag : ''}`,
      osNames: { windows: 'Windows', linux: 'Linux', 'macos-arm64': 'macOS (ARM64)', 'macos-intel': 'macOS (Intel)' }
    },
    fa: {
      docTitle: 'NeTracker - ببینید ترافیک اینترنت شما کجا می‌رود',
      navOverview: 'معرفی',
      navFocus: 'حالت Focus',
      navInstall: 'نصب',
      navSecurity: 'امنیت',
      langSwitch: 'EN',
      themeLight: 'روشن',
      themeDark: 'تیره',
      latestLabel: 'آخرین نسخه رسمی',
      heroTitle: 'ببینید ترافیک اینترنت شما کجا می‌رود.',
      heroLead: 'یک مانیتور شبکه سبک و حریم‌خصوصی‌محور ساخته‌شده با Rust خالص و رابط بومی Slint. مصرف زنده هر برنامه را روی ویندوز، لینوکس و مک ببینید و با Focus Mode جلوی دانلودهای پنهانی پس‌زمینه را حین بازی بگیرید.',
      allReleases: 'همه نسخه‌ها',
      metaMit: 'لایسنس MIT',
      metaNative: 'بدون WebView2 و Electron',
      metaZero: 'صفر تله‌متری',
      simCaption: 'پیش‌نمایش تعاملی: برای چرخش سه‌بعدی موس را حرکت دهید یا Focus Mode را روشن کنید تا مسدود شدن برنامه‌های پس‌زمینه شبیه‌سازی شود.',
      previewCaption: 'رابط دسکتاپ NeTracker در دو حالت روشن و تیره، رندرشده به‌صورت بومی با Slint 1.9.',
      cap1Title: 'Rust خالص و رابط بومی Slint',
      cap1Body: 'به‌صورت یک فایل اجرایی سبک بدون WebView2، WebKitGTK، Electron یا سرویس پس‌زمینه کامپایل می‌شود. پایش فقط هنگام باز بودن برنامه اجرا می‌شود و با خروج کاملاً متوقف می‌شود.',
      cap2Title: 'تفکیک مصرف زنده به تفکیک برنامه',
      cap2Body: 'آمار لحظه‌ای دانلود و آپلود هر فایل اجرایی را با بکند بومی سیستم‌عامل (ETW ویندوز، NetHogs لینوکس و nettop مک) می‌خواند. تاریخچه فقط روی سیستم خودتان ذخیره می‌شود.',
      cap3Title: 'حالت Focus ضدکرش در ویندوز',
      cap3Body: 'با جلسات پویای Windows Filtering Platform (WFP) برنامه‌های غیرضروری را مسدود می‌کند تا فقط پروفایل بازی فعال و برنامه‌های مشترک Always Allowed بتوانند اتصال جدید باز کنند.',
      cap4Title: 'آپدیتر خودکار امضاشده و کراس‌پلتفرم',
      cap4Body: `همراه یک آپدیتر مستقل دوحالته با تایید امضای Ed25519، هش SHA-256 و بررسی سلامت پس از اجرا با Rollback خودکار. طراحی‌شده با پروژه متن‌باز خودمان: <a class="inline-link" href="${SKILL_URL}" target="_blank" rel="noopener">cross-platform-updater-skill</a>.`,
      focusTitle: 'لایه‌های اولویت‌بندی Focus Mode',
      focusP1: 'سرویس‌های به‌روزرسانی ویندوز، همگام‌سازهای ابری و لانچرها اغلب بدون اجازه پهنای باند مصرف می‌کنند. برای هر بازی یک پروفایل بسازید (یا کل پوشه بازی را اسکن کنید تا فایل‌های اجرایی بر اساس عمق شاخه اولویت‌بندی شوند) و برنامه‌های صوتی را در لیست مشترک Always Allowed نگه دارید.',
      focusP2: 'همه برنامه‌های پروفایل فعال با سیاست‌های QoS موقت در RAM (<code>ActiveStore</code>) و بدون هیچ‌گونه محدودیت سرعت، اولویت بالاتری نسبت به Always Allowed دارند.',
      fn1Title: 'فقط اتصالات جدید',
      fn1Body: 'WFP فقط اتصالات خروجی جدید را مسدود می‌کند. دانلودهای TCP که قبل از فعال‌سازی باز بوده‌اند ممکن است ادامه یابند؛ برای بهترین نتیجه قبل از روشن کردن Focus Mode برنامه‌های سنگین را ببندید.',
      fn2Title: 'محدوده QoS خروجی',
      fn2Body: 'تگ‌گذاری DSCP فقط روی ترافیک خروجی (آپلود) اثر می‌گذارد و در Wi-Fi (WMM) و روترهای دارای QoS مفید است. کنترل ترافیک ورودی نیازمند درایور امضاشده کرنل است و خارج از محدوده فعلی است.',
      fn3Title: 'بازیابی خودکار پس از کرش',
      fn3Body: 'استفاده از <code>FWPM_SESSION_FLAG_DYNAMIC</code>، سیاست‌های موقت رم و بازیابی خودکار خطای ETW 183 باعث می‌شود شبکه و مانیتورینگ پس از بستن یا کیل کردن برنامه بلافاصله به حالت عادی برگردند.',
      tier1Title: 'پروفایل بازی فعال',
      tier1Body: 'بالاترین اولویت خروجی برای بازی یا برنامه انتخاب‌شده.',
      tier2Title: 'لایه مشترک Always Allowed',
      tier2Body: 'مشترک بین همه پروفایل‌ها برای Discord، TeamSpeak و ابزارهای ارتباطی.',
      tier3Title: 'سرویس‌های پایه شبکه',
      tier3Code: 'مجاز',
      tier3Body: 'مسیرهای Loopback، DNS/DoT، DHCP، ICMPv4/ICMPv6 (Path MTU) و Dnscache باز می‌مانند تا دانلودها متوقف نشوند.',
      tier4Title: 'سایر برنامه‌ها',
      tier4Code: 'مسدود با WFP',
      tier4Body: 'آپدیترهای پس‌زمینه، همگام‌سازهای ابری و Windows Update نمی‌توانند اتصال جدید باز کنند.',
      installTitle: 'نصب NeTracker',
      winDesc: 'آرشیو پرتابل را دانلود و استخراج کنید. نیازی به نصب‌کننده یا WebView2 نیست. اگر پایش ETW یا Focus Mode نیاز به دسترسی داشت، روی <code>NeTracker.exe</code> راست‌کلیک کرده و <strong>Run as administrator</strong> را بزنید.',
      winDl: 'دانلود NeTracker-Windows-x64.zip',
      winNote: 'شامل <code>NeTracker.exe</code> و <code>NeTracker-Updater.exe</code>',
      linuxDesc: 'پکیج <code>nethogs</code> را نصب کنید و مجوز لازم را بدهید تا NeTracker بدون <code>sudo</code> اجرا شود، سپس آرشیو را استخراج کنید.',
      linuxDl: 'دانلود NeTracker-Linux-x64.tar.gz',
      macDesc: 'بیلدها به‌صورت ad-hoc امضا شده‌اند و notarize نیستند. فایل <code>NeTracker.app</code> را به <code>/Applications</code> منتقل کرده و قبل از اجرا پرچم قرنطینه را پاک کنید.',
      macArmDl: 'دانلود نسخه اپل سیلیکون (ARM64)',
      macIntelDl: 'دانلود نسخه اینتل (x64)',
      copyBtn: 'کپی',
      copyKey: 'کپی کلید',
      toastCopied: 'در کلیپ‌بورد کپی شد',
      toastCopyFail: 'کپی ناموفق بود',
      thPlatform: 'پلتفرم',
      thBackend: 'بکند پایش',
      thReqs: 'پیش‌نیازها',
      thUpdater: 'آپدیتر خودکار',
      reqWin: 'ویندوز ۱۰/۱۱ (دسترسی Admin برای ETW / Focus)',
      reqLinux: '<code>nethogs</code> با مجوز <code>cap_net_admin,cap_net_raw</code>',
      reqMac: 'مک‌اواس ۱۲+ (حذف پرچم قرنطینه)',
      updMac: 'داخلی درون <code>.app</code>',
      secTitle: 'تضمین‌های امنیتی و حریم خصوصی',
      secSub: 'قابل راستی‌آزمایی در هر ریلیز',
      sec1Key: 'جمع‌آوری داده',
      sec1Val: 'صفر تله‌متری، آنالیتیکس، گزارش کرش یا همگام‌سازی ابری. تمام آمار مصرف روزانه روی پوشه دیتای کاربر باقی می‌ماند.',
      sec2Key: 'امضای دیجیتال Ed25519',
      sec2Val: 'هر ریلیز شامل فایل <code>SHA256SUMS.txt.sig</code> امضاشده در CI است که قبل از بررسی هش‌ها با این کلید عمومی اعتبارسنجی می‌شود:',
      sec3Key: 'ایزوله‌سازی IPC محلی',
      sec3Val: 'تشخیص اجرای دوم و خروج ایمن آپدیت از Named Pipe اختصاصی کاربر (SDDL <code>SY</code>/<code>BA</code>/<code>IU</code>) در ویندوز یا Unix Domain Socket با مجوز <code>0600</code> در لینوکس و مک استفاده می‌کنند. هیچ پورت ثابت TCP باز نمی‌شود.',
      sec4Key: 'انتقال امن توکن خروج',
      sec4Val: 'توکن ۱۲۸ بیتی <code>exit_for_update</code> از طریق پایپ <code>stdin</code> (<code>--token-stdin</code>) منتقل می‌شود نه آرگومان‌های خط فرمان، تا در لیست پروسه‌ها دیده نشود.',
      sec5Key: 'قفل ضدبرگشت (Rollback Lock)',
      sec5Val: 'حداقل نسخه سازگار مستقیماً در هر دو باینری کامپایل و در متادیتای ریلیز ثبت می‌شود. هیچ فایل قفل قابل‌ویرایش روی دیسک وجود ندارد.',
      sec6Key: 'جایگزینی ایمن و Rollback',
      sec6Val: 'دانلودها به‌صورت جریانی (۶۴ کیلوبایت) با سقف حجم و بررسی زمان‌ثابت SHA-256 انجام می‌شوند. پس از آپدیت Silent، سلامت IPC چک می‌شود و در صورت کرش نسخه جدید، نسخه قبلی خودکار برگردانده می‌شود.',
      sec7Key: 'معماری آپدیتر',
      sec7Val: `ساخته‌شده بر اساس پروژه متن‌باز خودمان: <a class="inline-link" href="${SKILL_URL}" target="_blank" rel="noopener">cross-platform-updater-skill</a>.`,
      footSource: 'سورس‌کد',
      footReleases: 'ریلیزها',
      footChangelog: 'تغییرات',
      footUpdaterSkill: 'اسکیل آپدیتر',
      footLicense: 'لایسنس',
      dlFor: (osLabel, tag) => `دانلود برای ${osLabel}${tag ? ' ' + tag : ''}`,
      osNames: { windows: 'ویندوز', linux: 'لینوکس', 'macos-arm64': 'مک (ARM64)', 'macos-intel': 'مک (Intel)' }
    }
  };

  let currentLang = document.documentElement.getAttribute('lang') === 'fa' ? 'fa' : 'en';
  let activeVersionTag = document.getElementById('hero-version-tag')?.textContent?.trim() || '';

  // ---------- Theme Toggle ----------
  const themeBtn = document.getElementById('theme-toggle');
  const themeLabel = document.getElementById('theme-label');
  const metaTheme = document.getElementById('meta-theme-color');

  function updateThemeButtonLabel(theme) {
    const dict = I18N[currentLang];
    if (themeLabel) themeLabel.textContent = theme === 'dark' ? dict.themeLight : dict.themeDark;
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute('data-theme', theme);
    updateThemeButtonLabel(theme);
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

  // ---------- Language Toggle ----------
  const langBtn = document.getElementById('lang-toggle');

  function applyLang(lang) {
    currentLang = lang === 'fa' ? 'fa' : 'en';
    const dict = I18N[currentLang];
    document.documentElement.setAttribute('lang', currentLang);
    document.documentElement.setAttribute('dir', currentLang === 'fa' ? 'rtl' : 'ltr');
    document.title = dict.docTitle;
    if (langBtn) langBtn.textContent = dict.langSwitch;
    updateThemeButtonLabel(document.documentElement.getAttribute('data-theme') || 'dark');

    document.querySelectorAll('[data-i18n]').forEach(el => {
      const key = el.getAttribute('data-i18n');
      if (key && typeof dict[key] === 'string') {
        el.textContent = dict[key];
      }
    });
    document.querySelectorAll('[data-i18n-html]').forEach(el => {
      const key = el.getAttribute('data-i18n-html');
      if (key && typeof dict[key] === 'string') {
        el.innerHTML = dict[key];
      }
    });

    wireDownloadLinks(activeVersionTag);
    try { localStorage.setItem('netracker_lang', currentLang); } catch (_) {}
  }

  if (langBtn) {
    langBtn.addEventListener('click', () => {
      applyLang(currentLang === 'en' ? 'fa' : 'en');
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
      const dict = I18N[currentLang];
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text)
          .then(() => showToast(dict.toastCopied))
          .catch(() => showToast(dict.toastCopyFail));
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
  const assetFiles = {
    'windows': 'NeTracker-Windows-x64.zip',
    'linux': 'NeTracker-Linux-x64.tar.gz',
    'macos-arm64': 'NeTracker-macOS-ARM64.zip',
    'macos-intel': 'NeTracker-macOS-Intel.zip'
  };

  function wireDownloadLinks(versionTag) {
    activeVersionTag = versionTag || activeVersionTag;
    const base = activeVersionTag
      ? `https://github.com/${REPO}/releases/download/${activeVersionTag}/`
      : RELEASE_BASE;

    document.querySelectorAll('[data-asset]').forEach(a => {
      const file = assetFiles[a.getAttribute('data-asset')];
      if (file) a.href = base + file;
    });

    const primaryKey = detectedOs === 'macos' ? 'macos-arm64' : detectedOs;
    const file = assetFiles[primaryKey] || assetFiles.windows;
    const dict = I18N[currentLang];
    if (primaryCta) primaryCta.href = base + file;
    if (primaryLabel) primaryLabel.textContent = dict.dlFor(dict.osNames[primaryKey] || dict.osNames.windows, activeVersionTag);
    const verEl = document.getElementById('hero-version-tag');
    if (verEl && activeVersionTag) verEl.textContent = activeVersionTag;
  }

  applyLang(currentLang);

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

  // ---------- 3D Cursor-Reactive Tilt ----------
  const reducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
  const canHover = window.matchMedia && window.matchMedia('(hover: hover)').matches;
  const simStage = document.getElementById('sim-stage');
  const simFrame = document.getElementById('sim-frame');

  if (simStage && simFrame && !reducedMotion && canHover) {
    let targetRx = 0, targetRy = 0;
    let curRx = 0, curRy = 0;
    let rafId = null;

    function animateTilt() {
      curRx += (targetRx - curRx) * 0.075;
      curRy += (targetRy - curRy) * 0.075;
      simFrame.style.transform = `rotateX(${curRx.toFixed(3)}deg) rotateY(${curRy.toFixed(3)}deg)`;

      if (Math.abs(targetRx - curRx) > 0.01 || Math.abs(targetRy - curRy) > 0.01) {
        rafId = requestAnimationFrame(animateTilt);
      } else {
        curRx = targetRx;
        curRy = targetRy;
        simFrame.style.transform = (curRx === 0 && curRy === 0)
          ? ''
          : `rotateX(${curRx.toFixed(3)}deg) rotateY(${curRy.toFixed(3)}deg)`;
        rafId = null;
      }
    }

    function ensureTiltLoop() {
      if (rafId === null) rafId = requestAnimationFrame(animateTilt);
    }

    simStage.addEventListener('pointermove', e => {
      const rect = simStage.getBoundingClientRect();
      const px = (e.clientX - rect.left) / rect.width;
      const py = (e.clientY - rect.top) / rect.height;
      const nx = (px - 0.5) * 2;
      const ny = (py - 0.5) * 2;
      targetRx = -ny * 3.0;
      targetRy = nx * 3.5;
      simFrame.style.setProperty('--mx', `${(px * 100).toFixed(1)}%`);
      simFrame.style.setProperty('--my', `${(py * 100).toFixed(1)}%`);
      simFrame.style.setProperty('--sheen-opacity', '1');
      ensureTiltLoop();
    });

    simStage.addEventListener('pointerleave', () => {
      targetRx = 0;
      targetRy = 0;
      simFrame.style.setProperty('--sheen-opacity', '0');
      ensureTiltLoop();
    });
  }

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

  if (!reducedMotion) {
    setInterval(() => {
      if (!document.hidden) stepTelemetry();
    }, 950);
  }

  window.addEventListener('resize', drawChart);
})();

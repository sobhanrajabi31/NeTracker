<div align="center" dir="rtl">

<h1>
  <img src="assets/logo.svg" alt="NeTracker" width="38" height="38" align="absmiddle" />
  &nbsp;NeTracker
</h1>

<p><strong>Rust خالص | پایش لحظه‌ای هر برنامه | حالت Focus ویندوز | آپدیتر امضاشده با Ed25519 | صفر تله‌متری</strong></p>

<p>
  <a href="https://github.com/sobhanrajabi31/NeTracker/releases/latest">
    <img src="https://img.shields.io/badge/VERSION-v0.5.0-2563EB?style=for-the-badge&logo=github&logoColor=white" alt="آخرین نسخه" />
  </a>
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/LICENSE-MIT-16A34A?style=for-the-badge" alt="لایسنس MIT" />
  </a>
  <a href="#معرفی">
    <img src="https://img.shields.io/badge/UI-SLINT_1.9-38BDF8?style=for-the-badge&logoColor=0D1012" alt="رابط Slint 1.9" />
  </a>
  <a href="https://sobhanrajabi31.github.io/NeTracker/">
    <img src="https://img.shields.io/badge/WEBSITE-LIVE_SITE-1E293B?style=for-the-badge" alt="وب‌سایت زنده" />
  </a>
</p>

<p>
  <a href="#پشتیبانی-پلتفرمها">
    <img src="https://img.shields.io/badge/PLATFORMS-WIN_%7C_MACOS_%7C_LINUX-10B981?style=for-the-badge" alt="پلتفرم‌ها" />
  </a>
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">
    <img src="https://img.shields.io/badge/UPDATER-ED25519_%2B_SHA--256-D97706?style=for-the-badge" alt="آپدیتر Ed25519 + SHA-256" />
  </a>
  <a href="#معرفی">
    <img src="https://img.shields.io/badge/PRIVACY-ZERO_TELEMETRY-16A34A?style=for-the-badge" alt="صفر تله‌متری" />
  </a>
</p>

<p>
  <a href="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/build.yml">
    <img src="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/build.yml/badge.svg" alt="وضعیت بیلد" />
  </a>
  <a href="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/pages.yml">
    <img src="https://github.com/sobhanrajabi31/NeTracker/actions/workflows/pages.yml/badge.svg" alt="وضعیت Pages" />
  </a>
  <img src="https://img.shields.io/badge/Rust-stable-000000?style=flat&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Slint-1.9-2379F4?style=flat" alt="Slint 1.9" />
  <img src="https://img.shields.io/badge/Windows-ETW_%2B_WFP-0078D4?style=flat" alt="Windows ETW + WFP" />
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">
    <img src="https://img.shields.io/badge/Blueprint-cross--platform--updater--skill-1E293B?style=flat" alt="cross-platform-updater-skill" />
  </a>
</p>

<p>
  یک <strong>مانیتور شبکه سبک و حریم‌خصوصی‌محور</strong> با حالت گیمینگ Focus Mode برای ویندوز، مک‌اواس و لینوکس.<br />
  ساخته‌شده با Rust خالص و رابط بومی Slint — بدون WebView2، بدون سرویس پس‌زمینه و بدون هیچ‌گونه تله‌متری.
</p>

<p>
  <a href="https://sobhanrajabi31.github.io/NeTracker/">وب‌سایت زنده و شبیه‌ساز</a> |
  <a href="#نصب">راهنمای نصب</a> |
  <a href="#حالت-focus-ویندوز">حالت Focus</a> |
  <a href="https://github.com/sobhanrajabi31/NeTracker/releases">ریلیزها</a> |
  <a href="https://github.com/sobhanrajabi31/cross-platform-updater-skill">اسکیل آپدیتر</a>
</p>

<p>
  <a href="README.md">English</a> | <strong>فارسی</strong>
</p>

</div>

---

<p align="center">
  <img src="assets/preview.jpg" alt="پیش‌نمایش رابط روشن و تیره NeTracker" width="100%" />
</p>

<div dir="rtl">

## معرفی

سرویس‌های ویندوزی، آپدیترها و برنامه‌های پس‌زمینه اغلب بدون اجازه دانلود یا آپلود انجام می‌دهند و باعث بالا رفتن پینگ در بازی‌های آنلاین می‌شوند. **NeTracker** مصرف شبکه هر برنامه را به‌صورت محلی و بدون همگام‌سازی ابری، آنالیتیکس یا دیمن دائمی پایش می‌کند و در ویندوز قابلیت **Focus Mode** (مبتنی بر WFP) را برای محدود کردن دسترسی اینترنت به پروفایل بازی فعال و برنامه‌های مشترک **Always Allowed** ارائه می‌دهد. رابط کاربری با Slint `1.9` به‌صورت بومی ساخته شده و فقط تا زمانی که برنامه باز است اجرا می‌شود.

## ویژگی‌ها

- **حالت گیمینگ Focus Mode (ویندوز):** مسدودسازی برنامه‌های پس‌زمینه با جلسات پویای WFP کرنل، پروفایل اختصاصی برای هر بازی، اسکن خودکار پوشه، لایه مشترک **Always Allowed** و اولویت‌بندی خروجی QoS — جزئیات در [حالت Focus](#حالت-focus-ویندوز).
- شمارنده زنده دانلود و آپلود به تفکیک هر برنامه و نمودار ۶۰ ثانیه‌ای HiDPI همراه با Tooltip تعاملی
- چیدمان واکنش‌گرای ۵ تبی (`Overview`، `Applications`، `Focus`، `Settings`، `About`) با سایدبار در صفحه‌های عریض و نوار پایین در عرض کم
- ردیف‌های بازشونده برای مشاهده جزئیات سهم دانلود/آپلود، سرعت لحظه‌ای و نام پروسه هر برنامه
- ذخیره محلی آمار مصرف روزانه و حفظ اندازه و وضعیت پنجره
- پشتیبانی کراس‌پلتفرم از System Tray، اجرا هنگام بالا آمدن سیستم و جلوگیری از اجرای دوم (Single-Instance)
- آپدیتر خودکار مستقل (`NeTracker-Updater`) با امضای دیجیتال Ed25519 (`SHA256SUMS.txt.sig`)، بررسی زمان‌ثابت `SHA256SUMS.txt`، کانال IPC بومی (Named Pipe / سوکت `0600`)، انتقال توکن از `stdin`، بررسی سلامت پس از اجرا با Rollback خودکار و کانال‌های Official / Pre-release — ساخته‌شده با [cross-platform-updater-skill](https://github.com/sobhanrajabi31/cross-platform-updater-skill)
- تم روشن و تیره با هویت بصری برداری (Vector)
- ترد پایش مستقل که با خروج از برنامه کاملاً متوقف می‌شود
- بدون WebView2 / WebKitGTK، بدون سرویس دائمی، بدون همگام‌سازی ابری و بدون تله‌متری

## حالت Focus (ویندوز)

**Focus Mode** از جلسات پویای Windows Filtering Platform (WFP) استفاده می‌کند تا همه برنامه‌های غیرضروری را مسدود کند و فقط فایل‌های اجرایی مجاز به شبکه دسترسی داشته باشند.

- **پروفایل اختصاصی بازی و اسکن پوشه:** ساخت، جابه‌جایی و حذف پروفایل‌های نام‌گذاری‌شده (همراه با تایید حذف؛ در هر لحظه یک پروفایل فعال). می‌توانید یک فایل `.exe` اضافه کنید یا کل پوشه بازی را انتخاب کنید تا پروفایلی با نام همان پوشه ساخته شود و همه فایل‌های `.exe` بر اساس عمق شاخه از بالا به پایین اولویت‌بندی شوند.
- **لایه مشترک `Always Allowed`:** برنامه‌هایی مثل Discord و TeamSpeak را بدون تکرار در همه پروفایل‌ها مجاز نگه دارید. برنامه‌های پروفایل فعال همیشه اولویت بالاتری از `Always Allowed` دارند.
- **اولویت خروجی QoS (`ActiveStore`) و محدودیت‌ها:** تگ‌های موقت DSCP در RAM (`46`/`40`/`34`/`30` برای پروفایل فعال و `26`/`18`/`14`/`10` برای `Always Allowed`) بدون هیچ‌گونه محدودیت سرعت اعمال می‌شوند. DSCP فقط روی بسته‌های **خروجی (آپلود)** اثر دارد و ممکن است در Wi-Fi (WMM) و روترهای دارای QoS مفید باشد؛ روی ترافیک **ورودی (دانلود)** اثری ندارد و بسیاری از ISPها آن را نادیده می‌گیرند. کنترل ترافیک ورودی نیازمند درایور کرنل امضاشده مایکروسافت (EV/WHQL) است که فعلاً خارج از محدوده پروژه است.
- **رفتار اتصال و ایمنی در برابر کرش:** WFP فقط اتصالات **جدید** را مسدود می‌کند، بنابراین دانلودهای TCP که از قبل باز بوده‌اند ممکن است تا زمان بسته شدن ادامه یابند. سرویس‌های پایه مثل Loopback، ICMPv4/ICMPv6 (Path MTU)، DNS/DoT/DHCP و `NT SERVICE\Dnscache` مجاز می‌مانند اما Windows Update مسدود می‌شود. استفاده از `FWPM_SESSION_FLAG_DYNAMIC`، سیاست‌های موقت رم و بازیابی خودکار خطای ETW `183` باعث می‌شود پس از خروج یا کیل شدن برنامه از Task Manager، شبکه و مانیتورینگ بلافاصله بازیابی شوند.

## پشتیبانی پلتفرم‌ها

| پلتفرم | بکند پایش | پیش‌نیازها و نکات |
| --- | --- | --- |
| Windows 10/11 x64 | ETW (`native/windows.cpp`) | بدون نیاز به WebView2. استفاده از `winit-software` برای ریسایز بدون پارگی تصویر. در صورت خطای دسترسی ETW با دسترسی Administrator اجرا کنید. |
| Linux x64 | NetHogs (`nethogs`) | نصب `nethogs` و کتابخانه‌های X11/Wayland/OpenGL. نیاز به مجوزهای `cap_net_admin` و `cap_net_raw`. |
| macOS ARM64 & Intel | `nettop` (داخلی) | امضای ad-hoc (بدون Notarization اپل). |

## نصب

آخرین آرشیو سیستم‌عامل خود را از صفحه [ریلیزها](https://github.com/sobhanrajabi31/NeTracker/releases) دانلود کنید.

### ویندوز

فایل `NeTracker-Windows-x64.zip` را استخراج کرده و `NeTracker.exe` را اجرا کنید (فایل `NeTracker-Updater.exe` در همان پوشه برای آپدیت خودکار و مستقل قرار دارد). اگر دسترسی پایش ETW رد شد، با **Run as administrator** اجرا کنید.

### لینوکس (Ubuntu / Debian)

بسته `nethogs` را نصب کرده و مجوزهای ضبط بسته را فعال کنید تا NeTracker بدون `sudo` اجرا شود:

</div>

```bash
sudo apt update && sudo apt install -y nethogs
sudo setcap "cap_net_admin,cap_net_raw+ep" "$(which nethogs)"
```

<div dir="rtl">

فایل `NeTracker-Linux-x64.tar.gz` را استخراج و اجرا کنید:

</div>

```bash
mkdir -p ~/.local/share/netracker
tar -xzf ~/Downloads/NeTracker-Linux-x64.tar.gz -C ~/.local/share/netracker
chmod +x ~/.local/share/netracker/NeTracker ~/.local/share/netracker/NeTracker-Updater
~/.local/share/netracker/NeTracker
```

<div dir="rtl">

### مک‌اواس (Apple Silicon و Intel)

فایل `NeTracker-macOS-ARM64.zip` یا `NeTracker-macOS-Intel.zip` را دانلود کرده، به `/Applications` منتقل کنید و پرچم قرنطینه Gatekeeper را بردارید:

</div>

```bash
unzip ~/Downloads/NeTracker-macOS-*.zip -d /Applications
xattr -dr com.apple.quarantine /Applications/NeTracker.app
open /Applications/NeTracker.app
```

<div dir="rtl">

## ریلیز و نسخه‌گذاری

NeTracker از [Semantic Versioning](https://semver.org/) پیروی می‌کند و `Cargo.toml` تنها منبع حقیقت نسخه است. با هر پوش روی `main`/`master` ورکفلوی `.github/workflows/build.yml`:

1. نسخه را از `Cargo.toml` بررسی و تایید می‌کند.
2. ۵ آرشیو می‌سازد: `NeTracker-Windows-x64.zip`، `NeTracker-Linux-x64.tar.gz`، `NeTracker-macOS-ARM64.zip`، `NeTracker-macOS-Intel.zip` و `NeTracker-Source.zip`.
3. برنچ `main`/`master` نسخه رسمی `v<version>` و برنچ‌های `fix/**`، `feat/**` و `hotfix/**` نسخه‌های تستی SemVer 2.0 (`v<version>-test.<N>`) را همراه با `SHA256SUMS.txt`، امضای Ed25519 (`SHA256SUMS.txt.sig`) و `Rollback-Lock` منتشر می‌کنند. پس از انتشار موفق نسخه رسمی، همه pre-releaseها و تگ‌های بازه `(prev_official, target_official]` خودکار پاک می‌شوند.
4. مقادیر `lock_rollback` و `min_rollback_version` مستقیماً در هر دو باینری کامپایل می‌شوند (بدون فایل قفل دیسکی) و در صورت قفل بودن، هیچ گزینه‌ای برای بازگشت به عقب نمایش داده نمی‌شود.
5. بج نسخه در `README.md` و `README.fa.md` پس از انتشار نسخه رسمی به‌صورت خودکار به‌روز می‌شود.

## بیلد از سورس

</div>

```bash
# پیش‌نیاز اجرا روی اوبونتو
sudo apt install nethogs

# بیلد نسخه Release
cargo build --release --workspace

# اجرای تست‌ها
cargo test --workspace
```

<div dir="rtl">

## محدودیت‌ها

- شمارش مصرف از لحظه باز شدن برنامه شروع می‌شود و ترافیک قبل از آن بازیابی نمی‌شود.
- تفکیک مصرف هر پروسه به‌صورت Best Effort انجام می‌شود و VPN یا شبکه محلی می‌تواند روی آمار اثر بگذارد.
- قالب خروجی `nethogs` و `nettop` ممکن است در نسخه‌های مختلف سیستم‌عامل متفاوت باشد.
- گزارش افت رویدادهای ETW هنوز پیاده‌سازی نشده است؛ مناسب صورت‌حساب مالی نیست.

## لایسنس

[MIT](LICENSE)

</div>

# Masukaba

**Free QR codes that never expire.** Made by KoolHippo LLC and given to the
community as open source.

*Masu* (枡) is a little square wooden box from Japan. Masukaba is a hippo who
keeps your codes in one.

## Why this exists

Many "free" QR websites make *dynamic* codes. The code on your printed menu or
sign really points at their server, and when the trial ends or a payment is
missed, the code stops working. Small businesses find out when customers
complain.

Masukaba only makes **static** codes. Everything the code needs is inside the
picture itself, so:

- it works forever, with no account, no subscription and no scan limit
- nothing goes through our servers (there are none)
- the app has no ads, no tracking and no analytics, and the Android app does
  not even ask for internet permission

## What it does

- Code types: website link, Google review link, Wi-Fi sign-in, contact card
  (vCard), email, phone, text message, plain text, **calendar event**, **map
  location**, **payment link** (PayPal.me, Venmo, Cash App; the code only opens
  your public page, Masukaba never touches money)
- Colors, dot shapes (square, rounded, dots), rounded corners, optional logo in
  the middle, and **brand kits** (save your colors and logo, reuse in one click)
- **Every code is scan-checked** with a real QR reader before you save it, and
  the app warns about low contrast or inverted colors
- **Scan and check**: open a picture or screenshot of any QR code to see what's
  inside, with offline warnings for look-alike sites, short links, "dynamic" QR
  services that can expire, hidden "@" tricks and file downloads. Links are
  never visited. One click makes a never-expiring copy.
- **Batch**: paste a list or spreadsheet cells, or open a CSV, and get up to 500
  codes at once as a ZIP (PNG + SVG) or print sheets (PDF)
- Export PNG (1200 px), SVG and EPS (vector, for print shops and sign makers),
  copy to clipboard, share
- Print-ready sheets as PDF/PNG on US Letter or A4: counter sign, table tent,
  flyers (2 per page), mini signs (4 per page), business cards (10 per page),
  round stickers (20 per page), with quick wording ("Scan for our menu"…)
- Drag and drop on Windows (picture = logo or scan, CSV = batch); "Share to
  Masukaba" on Android; dark mode; keyboard shortcuts (F1)
- "My codes" library on your device
- English, Español, Français, Português, Deutsch (Android also 日本語)

## Download and run

| Platform | How |
|---|---|
| Windows 10/11 | `Masukaba.exe` (one file, no install). Data: `%APPDATA%\KoolHippo\Masukaba` |
| Android 8+ | APK from Releases (Google Play listing later) |
| Linux | build from source (below) |

## Build from source

Desktop (current stable Rust):

```sh
cargo test --workspace
cargo build --release -p masukaba-desktop          # Linux
cargo build --release -p masukaba-desktop --target x86_64-pc-windows-gnu   # Windows (mingw)
```

Android (JDK 17+, Android SDK with platform 37.1):

```sh
cd android
./gradlew :app:testDebugUnitTest :app:assembleDebug
```

## Layout

- `core/` Rust: payload formats, drawing, scan check, print sheets
- `desktop/` Rust + egui: the Windows/Linux app
- `android/` Kotlin + Jetpack Compose: the Android app (same formats, ZXing)
- `tools/` icon and translation generators

## Privacy

See [PRIVACY.md](PRIVACY.md). Short version: Masukaba collects nothing.

## Feedback

Settings, then "Send feedback" opens an email to koolhippollc@gmail.com. Bugs
and ideas are also welcome as GitHub issues. Security problems: see
[SECURITY.md](SECURITY.md).

## License

Code: [Apache License 2.0](LICENSE), Copyright 2026 KoolHippo LLC. Third-party
parts: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The name and hippo
artwork are not covered by the code license: [BRAND-NOTICE.md](BRAND-NOTICE.md).

QR Code is a registered trademark of DENSO WAVE INCORPORATED. Masukaba is not
affiliated with or endorsed by DENSO WAVE.

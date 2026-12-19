<p align="center"><img src="docs/img/icon.png" width="110" alt="Kodzy hippo icon"></p>

# Kodzy

**Free QR codes that never expire.** For Windows, Mac, Linux and Android. Made by
[KoolHippo LLC](https://koolhippo.com/open-source) and given to the community as open source.

**[⬇ Download Kodzy](https://cybergorisrepo-cmyk.github.io/masukaba/)** (picks the right file for your computer, with simple first-open steps) ·
**[📖 Quick guide](docs/GUIDE.md)** (Wi-Fi signs, menus, reviews, batch, checking a code) ·
**[📚 Full user guides](docs/guides/README.md)** (quick start, technical, IT managers, executives)

<p align="center">
  <img src="docs/img/make.webp" width="32%" alt="Making a code that scans perfectly">
  <img src="docs/img/scan.webp" width="32%" alt="The scanner warns about a fake PayPal link">
  <img src="docs/img/batch.webp" width="32%" alt="Many codes from one pasted list">
</p>

*Masu* (枡) is a little square wooden box from Japan. Kodzy is a hippo who
keeps your codes in one.

## Why this exists

Many "free" QR websites make *dynamic* codes. The code on your printed menu or
sign really points at their server, and when the trial ends or a payment is
missed, the code stops working. Small businesses find out when customers
complain.

Kodzy only makes **static** codes. Everything the code needs is inside the
picture itself, so:

- it works forever, with no account, no subscription and no scan limit
- nothing goes through our servers (there are none)
- the app has no ads, no tracking and no analytics, and the Android app does
  not even ask for internet permission

## What it does

- Code types: website link, Google review link, Wi-Fi sign-in, contact card
  (vCard), email, phone, text message, plain text, **calendar event**, **map
  location**, **payment link** (PayPal.me, Venmo, Cash App; the code only opens
  your public page, Kodzy never touches money)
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
  Kodzy" on Android; dark mode; keyboard shortcuts (F1)
- "My codes" library on your device
- English, Español, Français, Português, Deutsch (Android also 日本語)

## Download and run

| Computer | File | First time you open it |
|---|---|---|
| Windows 10/11 | [Masukaba-Windows.exe](https://github.com/cybergorisrepo-cmyk/masukaba/releases/latest/download/Masukaba-Windows.exe) (one file, no install) | If "Windows protected your PC" appears: **More info → Run anyway** |
| Mac (Apple Silicon + Intel, macOS 11+) | [Masukaba-Mac.dmg](https://github.com/cybergorisrepo-cmyk/masukaba/releases/latest/download/Masukaba-Mac.dmg) | Drag to Applications and open it. If the Mac says it can't verify the app: **Done**, then **System Settings → Privacy & Security → Open Anyway**. (macOS 14 and older: right-click → Open.) |
| Linux x86-64 | [Masukaba-Linux.AppImage](https://github.com/cybergorisrepo-cmyk/masukaba/releases/latest/download/Masukaba-Linux.AppImage) | Right-click → Properties → **Allow executing as program**, or `chmod +x`. Ubuntu may need `sudo apt install libfuse2t64` once. |
| Android 8+ | Coming to Google Play | |

Why the warnings? The downloads aren't code-signed yet (signing certificates cost
money every year). The full source is here, and the files are built by GitHub
Actions straight from it ([release workflow](.github/workflows/release.yml)).

Where your codes are kept: Windows `%APPDATA%\KoolHippo\Masukaba`, Mac
`~/Library/Application Support/KoolHippo/Masukaba`, Linux
`~/.local/share/KoolHippo/Masukaba`. Nothing is uploaded.

## Build from source

Desktop (current stable Rust):

```sh
cargo test --workspace
cargo build --release -p masukaba-desktop          # this computer (Windows, Mac or Linux)
cargo build --release -p masukaba-desktop --target x86_64-pc-windows-gnu   # Windows from Linux (mingw)
packaging/linux/build-appimage.sh path/to/appimagetool   # Linux AppImage
```

Linux needs the usual desktop libraries (`libxkbcommon-dev`, `libwayland-dev`).
Mac packaging (universal app + .dmg) is in the release workflow.

Making a release: bump the version in `Cargo.toml` and
`android/app/build.gradle.kts`, add a `CHANGELOG.md` entry, update
`packaging/RELEASE_NOTES.md`, then publish a GitHub release with a tag like
`v0.2.0`. GitHub Actions builds the Windows, Mac and Linux files and attaches
them to that release.

Android (JDK 17+, Android SDK with platform 37.1):

```sh
cd android
./gradlew :app:testDebugUnitTest :app:assembleDebug
```

## Layout

- `core/` Rust: payload formats, drawing, scan check, print sheets
- `desktop/` Rust + egui: the Windows, Mac and Linux app
- `android/` Kotlin + Jetpack Compose: the Android app (same formats, ZXing)
- `tools/` icon and translation generators
- `packaging/` Mac app bundle info, Linux AppImage files, release notes
- `docs/` the download page (GitHub Pages)

## Privacy

See [PRIVACY.md](PRIVACY.md). Short version: Kodzy collects nothing.

## Feedback

We'd love to hear how Kodzy works for you:

- **Something broken?** [Report a problem](https://github.com/cybergorisrepo-cmyk/masukaba/issues/new?template=bug.yml)
- **Have an idea?** [Suggest a feature](https://github.com/cybergorisrepo-cmyk/masukaba/issues/new?template=idea.yml)
- **Questions or show what you made:** [Discussions](https://github.com/cybergorisrepo-cmyk/masukaba/discussions)
- **No GitHub account?** In the app, Settings > "Send feedback" opens an email to
  koolhippollc@gmail.com.

Security problems: please report privately, see [SECURITY.md](SECURITY.md).

## License

Code: [Apache License 2.0](LICENSE), Copyright 2026 KoolHippo LLC. Third-party
parts: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). The name and hippo
artwork are not covered by the code license: [BRAND-NOTICE.md](BRAND-NOTICE.md).

QR Code is a registered trademark of DENSO WAVE INCORPORATED. Kodzy is not
affiliated with or endorsed by DENSO WAVE. PayPal, Venmo and Cash App are
trademarks of their owners; Kodzy only makes codes that open their public
pages and is not affiliated with them.

**Disclaimer:** Kodzy is provided "as is", without warranty of any kind, as
the license explains. Always test-scan a code before you print many copies;
KoolHippo LLC is not responsible for printing costs or codes that point to the
wrong place.

See [CHANGELOG.md](CHANGELOG.md) for what changed in each version.

## More from KoolHippo

Kodzy is one of KoolHippo's open-source tools. See them all at
[koolhippo.com/open-source](https://koolhippo.com/open-source), including
[CryptoLab](https://github.com/cybergorisrepo-cmyk/cryptolab), a free desktop app for
learning how encryption works by building and breaking it.

# Changelog

## Unreleased

### Changed
- App renamed from Masukaba to Kodzy (display name, store text, docs). App IDs, package names and data file names stay the same so existing installs, saved data and store listings keep working.
- Security: build workflows are read-only except the step that publishes a release, every GitHub Action is pinned to an exact commit, and Dependabot keeps actions and libraries up to date.

## 0.2.0 (2026-12-13)
- New code types: calendar event, map location, payment link (PayPal, Venmo, Cash App).
- Scan and check: read a QR code from any picture, with offline link warnings.
- Batch: many codes at once from a list, spreadsheet paste or CSV, to ZIP or PDF.
- Brand kits, flyer and mini-sign layouts, quick wording, EPS export.
- Drag and drop (Windows), share-to (Android), dark mode, keyboard shortcuts.
- Downloads for Windows, Mac (Apple Silicon + Intel) and Linux (AppImage), built
  by GitHub Actions, plus a download page with simple first-open steps.
- Mac: codes are kept in Application Support and the app follows the Mac's language.
- Batch: ready-made Wi-Fi/contact/event codes work under any header.
- Scan: a code that shows signs of a trick is never offered for copying.
- Fixes: the Android app no longer crashes at launch; the window always fits the screen (close button visible); copy and paste
  in text boxes; text boxes named for screen readers; readable log times.

## 0.1.0 (2026-12-13)
First version: Windows/Linux desktop app and Android app. Eight code types,
styles and logo, scan check, PNG/SVG export, print sheets (sign, table tent,
cards, stickers), My codes library, 5 languages (Android 6).

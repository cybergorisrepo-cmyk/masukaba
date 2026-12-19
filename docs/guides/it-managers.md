# Kodzy: IT manager guide

Kodzy makes static QR codes on the computer or phone. This page covers what it installs, what it sends over the network and how to manage it.

![How Kodzy works](diagrams/how-it-works.png)

## At a glance

| Question | Answer |
|---|---|
| Publisher | KoolHippo LLC. Open source, Apache License 2.0 |
| Platforms | Windows 10/11 (one .exe, no installer), Mac (macOS 11+, .dmg), Linux (AppImage), Android 8+ |
| Admin rights | Not needed |
| Network use | None. The app makes no network calls; the Android app has no INTERNET permission |
| Accounts, ads, analytics | None |
| Data stored | Saved codes and settings in one JSON file in the user's app-data folder (see the [technical guide](technical.md)) |
| Do codes depend on a vendor server? | No. Codes are static; they keep working if Kodzy is removed |
| Feedback button | Opens the user's own email app with a message to koolhippollc@gmail.com; nothing is sent without the user |

## Security points

- **Scan never opens links.** The Scan tab decodes pictures locally and warns about look-alike sites, short links, hidden "@" tricks and downloads. This makes it a safe first step for staff who receive QR codes by email or post.
- **No code signing yet.** Windows SmartScreen and Mac Gatekeeper show a first-run warning. Files are built by GitHub Actions straight from the public source; you can build from source if your policy requires it.
- **Wi-Fi codes contain the password in plain text** (that is how phones read them). Only print guest-network passwords.

## Rolling it out

1. Download from the Kodzy download page, or build from source (`cargo build --release -p masukaba-desktop`).
2. Copy the .exe to the PC (for example `KoolHippoApps\Kodzy\`). No installer, no services, nothing at startup.
3. Point staff to the [Quick start](quick-start.md).

To remove it: delete the app and the `KoolHippo\Masukaba` app-data folder. Printed codes keep working.

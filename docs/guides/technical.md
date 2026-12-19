# Kodzy: Technical guide

For power users, developers and whoever supports Kodzy. Kodzy is open source (Apache-2.0): the desktop app is Rust + egui, the Android app is Kotlin + Jetpack Compose, and both share the same formats and checks.

![How Kodzy works](diagrams/how-it-works.png)

## Parts

| Folder | What it is |
|---|---|
| `core/` | Rust library: payload formats (Wi-Fi, vCard, iCalendar event, map links, payment links…), QR drawing, scan check, link inspection, print sheets, batch parsing |
| `desktop/` | The Windows, Mac and Linux app (egui) |
| `android/` | The Android app (Compose, ZXing). No INTERNET permission |
| `packaging/` | Mac bundle, Linux AppImage, release notes |
| `docs/` | Download page (GitHub Pages) and these guides |

## Static codes

Kodzy only makes static codes: the data is encoded in the picture itself. There is no redirect server, so nothing can expire or be switched off later.

| Type | Encoded as |
|---|---|
| Link / Review | The URL (https:// added if missing) |
| Wi-Fi | `WIFI:T:WPA;S:<name>;P:<password>;;` with special characters escaped (`H:true;` added for hidden networks) |
| Contact | vCard 3.0 |
| Event | iCalendar `VEVENT` |
| Map location | A map search link (`https://www.google.com/maps/search/?api=1&query=…`) for the address or the latitude and longitude; opens in the maps app on iPhone and Android, no API key |
| Email / Phone / Text | `mailto:`, `tel:`, `SMSTO:` |
| Payment link | The public PayPal.me, Venmo or Cash App page URL |

## Scan check

Every code is rendered, then decoded again with a QR reader before it is shown as **Scans perfectly**. Kodzy also checks contrast and inverted colors. With a logo, the code uses the highest error correction level (H, about 30% recovery) and the logo is kept small (about 5% of the area) so the covered middle can be recovered.

![Make tab with scan check](images/make-wifi.png)

## Link inspection (Scan tab)

Pictures are decoded on the device. If the content is a link, Kodzy runs offline checks and **never visits it**:

| Check | Example that is flagged |
|---|---|
| Look-alike letters (punycode / mixed scripts) | `xn--pypal-4ve.com` |
| Brand look-alike (brand name in a host that is not the brand's own domain, including digit swaps 0→o and 1→l) | `paypal-support.example`, `paypal.com.secure-login.example`, `paypa1.com` |
| Short links | `bit.ly/…` |
| Dynamic QR services (codes that can expire) | known dynamic-QR redirect domains |
| Hidden user part | `https://paypal.com@evil.example/` |
| File downloads | `…/setup.exe` |

![Scan warning](images/scan.png)

Short brand names (3 to 5 letters) are only flagged when they are a whole part of the host name, to avoid false alarms such as "first" or "purchase".

## Batch

Paste tab- or comma-separated rows, or open a CSV. Up to 500 rows. Columns are detected by header (`name`, `url`, `text`, `phone`, `email`, `ssid`, `password`) or guessed per row: a URL becomes a Link, an email address an Email, a phone number a Phone, `ssid` + `password` a Wi-Fi code, anything else Plain text. Rows that cannot be made are skipped and listed with the line number and reason.

![Batch](images/batch.png)

Output: a ZIP with one PNG (1200 px) and one SVG per row, or print sheets as PDF with the chosen layout.

## Files

| What | Windows | Mac | Linux |
|---|---|---|---|
| Saved codes, brand kits, settings (`codes.json`, written atomically with a backup) | `%APPDATA%\KoolHippo\Masukaba\` | `~/Library/Application Support/KoolHippo/Masukaba/` | `~/.local/share/KoolHippo/Masukaba/` |
| Log | `…\Masukaba\logs\masukaba.log` | same folder | same folder |

The folder keeps the app's earlier name on purpose, so codes saved by earlier releases still load.

## Keyboard shortcuts

| Keys (Cmd on Mac) | Action |
|---|---|
| Ctrl+1 … Ctrl+5 | Make, Print, Batch, Scan, My codes |
| Ctrl+S | Save PNG (on Print: save the sheet) |
| Ctrl+Shift+C | Copy image |
| Ctrl+D | Save to My codes |
| Ctrl+P | Go to Print |
| Ctrl+O | Open: logo (Make), CSV (Batch), picture (Scan) |
| F1 | Show the shortcuts |

Drag and drop: a picture becomes your logo on Make, is scanned on Scan; a CSV becomes a batch.

## Build and test

```sh
cargo test --workspace
cargo build --release -p masukaba-desktop
cd android && ./gradlew :app:testDebugUnitTest :app:assembleDebug
```

Releases are built by GitHub Actions from a version tag (see `README.md`).

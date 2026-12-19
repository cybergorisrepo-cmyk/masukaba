# Kodzy: Quick start

*Five minutes from nothing to a printed sign. Your codes never expire.*

## What is Kodzy, in one sentence?

**Kodzy turns a web address, Wi-Fi password, phone number or other details into a QR code that keeps working forever.**

![How Kodzy works](diagrams/how-it-works.png)

## Before you start

Open Kodzy. Across the top are five tabs:

| Tab | What it is for |
|---|---|
| **Make** | Make one code and style it |
| **Print** | Turn your code into a sign, table tent, flyers, business cards or stickers |
| **Batch** | Make many codes at once from a list |
| **Scan** | Check a QR code someone else made before you trust it |
| **My codes** | Codes you saved, ready to open again |

## Step 1. Make a code

**Example:** a sign so café guests can join the Wi-Fi without typing.

1. On **Make**, click **Wi-Fi**.
2. Type the **Network name** (`Bluebird Cafe Guest`) and **Password** (`muffins2026`). Leave **Security** on WPA/WPA2/WPA3 unless your router says otherwise.
3. The code appears on the right. Wait for the green **Scans perfectly**: Kodzy has read the code back with a real QR reader.

![Making a Wi-Fi code](images/make-wifi.png)

Other types work the same way:

| Type | What to type | What happens when someone scans it |
|---|---|---|
| **Link** | `yourshop.com/menu` | Opens the page |
| **Review** | Your Google review link | Opens your review form |
| **Contact** | Name, phone, email | Saves you as a contact |
| **Email / Phone / Text message** | Address or number (and a message) | Starts an email, call or text |
| **Event** | Name, date `2026-12-20`, time `7:30 pm` | Adds it to their calendar |
| **Map location** | Address, or latitude and longitude | Opens the map |
| **Payment link** | PayPal, Venmo or Cash App username | Opens your public payment page. Kodzy never touches money |
| **Plain text** | Anything | Shows the text |

## Step 2. Style it (optional)

Under **Style**, pick a **Code color**, a **Background**, the **Dots** shape (Square, Rounded, Circles) and **Rounded corner squares**. Click **Add logo…** to put your logo in the middle, or click one of the round color presets.

Kodzy warns you if the colors are too light or swapped (light code on dark background), because some phones cannot read those.

Tip: save your colors and logo as a **Brand kit** to reuse them in one click.

## Step 3. Print it

Press **Print it…** (or the **Print** tab). Choose a **Layout**, the **Paper** (US Letter or A4), and a **Quick wording** button to fill in the headline. Edit the **Headline** and **Details** if you like.

![Printing a Wi-Fi sign](images/print.png)

| Layout | Good for |
|---|---|
| **Sign** | A counter or wall sign |
| **Table tent** | Fold in half and stand on a table |
| **Flyers (2)** | Two flyers per page |
| **Mini signs (4)** | Menus, doors, counters |
| **Business cards (10)** | Hand-outs |
| **Stickers (20)** | Round stickers for bags and boxes |

Press **Save PDF (print it from there)** and print the PDF. Tip: print one test copy and scan it with your phone before printing hundreds.

## Step 4. Save it

| Button | Use it for |
|---|---|
| **Save PNG** | Documents, email, social media |
| **Save SVG** / **Save EPS** | Print shops and sign makers (sharp at any size) |
| **Copy image** | Paste straight into Word, Canva or an email |
| **Save to My codes** | Keep it in Kodzy to change later |

![My codes](images/mycodes.png)

On **My codes**, press **Open** to change a saved code, or **Delete** to remove it.

## Many codes at once (Batch)

**Example:** one code per café table.

1. Open **Batch**.
2. Paste a list from Excel or Google Sheets (or press **Open CSV…**). One code per row, name first:
   ```
   Table 1, https://bluebirdcafe.example/t/1
   Table 2, https://bluebirdcafe.example/t/2
   Patio, https://bluebirdcafe.example/patio
   ```
3. Check **Codes ready** and the list underneath. Each row shows what Kodzy made from it. A row that is not a web address becomes a plain-text code (here, "Bar, not a link at all"); rows that cannot be made are listed with the reason.
4. Press **Save all (ZIP of PNG + SVG)**, or pick a layout and press **Print sheets (PDF)**. Tick **Print each row's name with its code** to label them.

![Batch](images/batch.png)

Batch codes use the style and logo from the **Make** tab.

## Is this QR code safe? (Scan)

Got a QR code by email, on a parking meter or on a flyer? Check it first.

1. Open **Scan**.
2. Press **Open picture…**, or **Paste picture** for a screenshot, or drag a picture onto the window.
3. Kodzy shows what is inside and warns about look-alike sites, short links, codes from "dynamic" services that can expire, hidden tricks and downloads. It **never opens the link**.

**Example:** this made-up code opens `paypa1.com` (with the number 1 instead of the letter l). Kodzy warns: *Mentions "PayPal" but isn't PayPal's real website.*

![Scanning a fake link](images/scan.png)

If a code is safe but comes from a service that can expire, press **Make a never-expiring copy** to make your own.

## Settings

Press **Settings** to change the language (English, Español, Français, Português, Deutsch), the look (Same as Windows, Light, Dark), see **Keyboard shortcuts** (or press **F1**), or send feedback.

![Settings](images/settings.png)

## If something goes wrong

| What you see | What to do |
|---|---|
| The check is not green | Make the code darker or the background lighter, make the logo smaller, or shorten the text |
| "That doesn't look like a web address" | Check the spelling, for example `yourshop.com` |
| Windows says "Windows protected your PC" when you first open Kodzy | Click **More info**, then **Run anyway** (the download is not code-signed yet) |
| A printed code does not scan | Print it bigger (at least 2 cm or 1 inch wide) and make sure the paper is not glossy under bright light |

Questions or ideas: koolhippollc@gmail.com.

// Every kind of code, in every style, with and without a logo, must scan back exactly.
package com.koolhippo.masukaba.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.nio.file.Files

class ScanTest {
    private fun filled(k: Kind) = when (k) {
        Kind.LINK -> Payload(kind = k, url = "koolhippo.com/menu?table=4")
        Kind.REVIEW -> Payload(kind = k, url = "https://g.page/r/ExampleReviewLink/review")
        Kind.WIFI -> Payload(kind = k, ssid = "Hippo Café; Guest", password = "watermelon:42")
        Kind.CONTACT -> Payload(kind = k, name = "Ana Pérez", org = "Ana's Bakery, LLC", title = "Owner", phone = "+1 205 555 0100",
            email = "ana@example.com", website = "example.com", address = "1 Main St, Birmingham, AL", note = "Open 7-3")
        Kind.EMAIL -> Payload(kind = k, email = "orders@example.com", subject = "Order", message = "Hi! I'd like…")
        Kind.PHONE -> Payload(kind = k, phone = "(205) 555-0100")
        Kind.SMS -> Payload(kind = k, phone = "205-555-0100", message = "JOIN")
        Kind.TEXT -> Payload(kind = k, text = "Thank you for visiting! ありがとう 🦛")
        Kind.EVENT -> Payload(kind = k, eventTitle = "Holiday open house; cocoa", startDate = "2026-12-20", startTime = "7:30 pm",
            location = "Hippo Café, Birmingham", note = "Free cocoa")
        Kind.LOCATION -> Payload(kind = k, address = "1 Main St, Birmingham, AL")
        Kind.PAYMENT -> Payload(kind = k, payApp = PayApp.CASHAPP, handle = "\$HippoCafe", amount = "12.50")
    }

    private fun logo(): Pixels {
        val p = Pixels(200, 120)
        for (y in 0 until 120) for (x in 0 until 200) {
            val d = Math.hypot(x - 100.0, y - 60.0)
            p.argb[y * 200 + x] = if (d < 55) 0xffa896ff.toInt() else 0
        }
        return p
    }

    @Test fun allKindsAllStylesScan() {
        val bad = mutableListOf<String>()
        var n = 0
        for (k in Kind.entries) for (dots in Dots.entries) for (round in listOf(false, true)) for (withLogo in listOf(false, true))
            for ((fg, bg) in listOf(0x1b163a to 0xffffff, 0x8a3c00 to 0xfff6e3, 0x000000 to null)) {
                val style = Style(fg = fg, bg = bg, dots = dots, roundCorners = round)
                val b = build(filled(k), style, 600, if (withLogo) logo() else null)
                if (b.scan != Scan.OK) bad += "$k $dots round=$round logo=$withLogo fg=$fg -> ${b.scan}"
                n++
            }
        assertEquals(Kind.entries.size * 3 * 2 * 2 * 3, n)
        assertTrue("${bad.size} failed:\n${bad.joinToString("\n")}", bad.isEmpty())
    }

    @Test fun svgHasFindersAndLogo() {
        val b = build(filled(Kind.WIFI), Style(dots = Dots.CIRCLE), 300, null)
        val s = svg(b.matrix, Style(dots = Dots.CIRCLE), byteArrayOf(1, 2, 3))
        assertTrue(s.startsWith("<svg") && s.trim().endsWith("</svg>"))
        assertEquals(3, Regex("stroke-width=\"1\"").findAll(s).count())
        assertTrue(s.contains("data:image/png;base64,"))
    }

    @Test fun epsHasHeaderFindersAndLogo() {
        val b = build(filled(Kind.LINK), Style(roundCorners = true), 300, null)
        val e = eps(b.matrix, Style(roundCorners = true), logo())
        assertTrue(e.startsWith("%!PS-Adobe-3.0 EPSF-3.0\n%%BoundingBox: 0 0 216 216"))
        assertTrue(e.trim().endsWith("%%EOF"))
        assertEquals(3, Regex("rr eofill").findAll(e).count())
        assertTrue(e.contains("false 3 colorimage"))
        assertTrue(!e.contains(",")) // numbers always use a dot, whatever the phone's language
    }

    @Test fun findsCodeInPhotoLikePicture() {
        // A small code in the corner of a big, busy picture, plus a light-on-dark one.
        val code = build(filled(Kind.PAYMENT), Style(), 300, null).pixels
        val big = Pixels(2600, 1800)
        for (i in big.argb.indices) big.argb[i] = if ((i / 37) % 2 == 0) 0xffd8cfc0.toInt() else 0xffc9bfae.toInt()
        for (y in 0 until 300) for (x in 0 until 300) big.argb[(y + 1400) * 2600 + x + 2200] = code.argb[y * 300 + x]
        assertEquals(filled(Kind.PAYMENT).encode(), findCode(big))
        val inv = Pixels(300, 300, IntArray(code.argb.size) { code.argb[it] xor 0x00ffffff })
        assertEquals(filled(Kind.PAYMENT).encode(), findCode(inv))
    }

    @Test fun libraryKeepsKitsAndTheme() {
        val dir: File = Files.createTempDirectory("masukaba").toFile()
        val st = Store(dir)
        st.save(Library(kits = listOf(BrandKit("Café", Style(fg = 0x0b4f3a), "AAEC")), theme = ThemeChoice.DARK))
        val lib = st.load().first
        assertEquals("Café", lib.kits[0].name)
        assertEquals(0x0b4f3a, lib.kits[0].style.fg)
        assertEquals(ThemeChoice.DARK, lib.theme)
        // A library saved by version 0.1 (no kits, no theme) still opens.
        File(dir, "codes.json").writeText("""{"schema":1,"codes":[]}""")
        assertEquals(ThemeChoice.SYSTEM, st.load().first.theme)
    }

    @Test fun invertedWarns() {
        assertTrue(StyleWarning.INVERTED in Style(fg = 0xffffff, bg = 0x141414).warnings())
        assertTrue(Style().warnings().isEmpty())
    }

    @Test fun storeRoundTripBackupAndDamage() {
        val dir: File = Files.createTempDirectory("masukaba").toFile()
        val st = Store(dir)
        assertTrue(st.load().first.codes.isEmpty())
        st.save(Library(codes = listOf(Design(name = "a"))))
        st.save(Library(codes = listOf(Design(name = "a"), Design(name = "b", logoPng = "AAEC"))))
        val (lib, note) = st.load()
        assertEquals(2, lib.codes.size)
        assertEquals(null, note)
        assertEquals(listOf<Byte>(0, 1, 2), lib.codes[1].logoBytes()!!.toList())
        File(dir, "codes.json").writeText("{broken")
        val (lib2, note2) = st.load()
        assertEquals(1, lib2.codes.size)
        assertTrue(note2 != null)
    }
}

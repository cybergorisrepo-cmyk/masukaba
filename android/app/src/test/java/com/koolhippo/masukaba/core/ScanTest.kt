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
        assertEquals(8 * 3 * 2 * 2 * 3, n)
        assertTrue("${bad.size} failed:\n${bad.joinToString("\n")}", bad.isEmpty())
    }

    @Test fun svgHasFindersAndLogo() {
        val b = build(filled(Kind.WIFI), Style(dots = Dots.CIRCLE), 300, null)
        val s = svg(b.matrix, Style(dots = Dots.CIRCLE), byteArrayOf(1, 2, 3))
        assertTrue(s.startsWith("<svg") && s.trim().endsWith("</svg>"))
        assertEquals(3, Regex("stroke-width=\"1\"").findAll(s).count())
        assertTrue(s.contains("data:image/png;base64,"))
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

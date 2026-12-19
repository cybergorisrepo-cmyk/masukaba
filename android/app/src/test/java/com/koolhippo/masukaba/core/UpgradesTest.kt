// Same cases as the desktop core (payload.rs, inspect.rs, batch.rs) so both apps agree.
package com.koolhippo.masukaba.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.ByteArrayInputStream
import java.util.zip.ZipInputStream

class UpgradesTest {
    private fun ev(sd: String, st: String, ed: String, et: String) = Payload(
        kind = Kind.EVENT, eventTitle = "Grand opening; free cake", location = "12 Main St, Mobile",
        startDate = sd, startTime = st, endDate = ed, endTime = et,
    )

    @Test fun eventTimedAndAllDay() {
        assertEquals(
            "BEGIN:VEVENT\r\nSUMMARY:Grand opening\\; free cake\r\nDTSTART:20261220T193000\r\nDTEND:20261220T203000\r\nLOCATION:12 Main St\\, Mobile\r\nEND:VEVENT",
            ev("2026-12-20", "7:30 pm", "", "").encode(),
        )
        assertTrue(ev("2026-12-31", "", "2026-12-31", "").encode().contains("DTSTART;VALUE=DATE:20261231\r\nDTEND;VALUE=DATE:20270101\r\n"))
        assertEquals(PayloadError.BAD_DATE, ev("2026-02-30", "", "", "").errorOrNull())
        assertEquals(PayloadError.BAD_TIME, ev("2026-02-03", "25:00", "", "").errorOrNull())
        assertEquals(PayloadError.END_BEFORE_START, ev("2026-02-03", "10:00", "2026-02-03", "09:00").errorOrNull())
        assertEquals(Triple(2028, 2, 29), parseDate("2028/2/29"))
        assertEquals(0 to 0, parseTime("12 am"))
        assertEquals(12 to 15, parseTime("12:15pm"))
    }

    @Test fun location() {
        assertEquals(
            "https://www.google.com/maps/search/?api=1&query=1%20Main%20St%2C%20Mobile%2C%20AL",
            Payload(kind = Kind.LOCATION, address = "1 Main St, Mobile, AL").encode(),
        )
        assertTrue(Payload(kind = Kind.LOCATION, lat = "30.6954", lng = "-88.0399").encode().endsWith("query=30.6954%2C-88.0399"))
        assertEquals(PayloadError.BAD_LOCATION, Payload(kind = Kind.LOCATION, lat = "95", lng = "0").errorOrNull())
    }

    @Test fun payments() {
        fun pay(a: PayApp, h: String, amt: String) = Payload(kind = Kind.PAYMENT, payApp = a, handle = h, amount = amt)
        assertEquals("https://paypal.me/HippoCafe", pay(PayApp.PAYPAL, "@HippoCafe", "").encode())
        assertEquals("https://paypal.me/HippoCafe/5.50", pay(PayApp.PAYPAL, "https://paypal.me/HippoCafe", "\$5.5").encode())
        assertEquals("https://cash.app/\$hippo/12.00", pay(PayApp.CASHAPP, "\$hippo", "12").encode())
        assertEquals("https://venmo.com/u/hippo-cafe", pay(PayApp.VENMO, "hippo-cafe", "9").encode())
        assertEquals(PayloadError.BAD_HANDLE, pay(PayApp.PAYPAL, "bad name!", "").errorOrNull())
        assertEquals(PayloadError.BAD_AMOUNT, pay(PayApp.PAYPAL, "ok", "0").errorOrNull())
        assertEquals(PayloadError.BAD_AMOUNT, pay(PayApp.PAYPAL, "ok", "1.234").errorOrNull())
    }

    @Test fun risks() {
        assertTrue(linkRisks("https://koolhippo.com/menu").isEmpty())
        assertTrue(linkRisks("https://www.paypal.com/x").isEmpty())
        assertTrue(linkRisks("https://g.page/r/abc/review").isEmpty())
        assertEquals(listOf(Risk.NotHttps), linkRisks("http://koolhippo.com"))
        assertTrue(Risk.IpAddress in linkRisks("https://203.0.113.9/login"))
        assertTrue(Risk.ShortLink in linkRisks("https://bit.ly/3abc"))
        assertTrue(Risk.DynamicQrService in linkRisks("https://qrco.de/bdXyz"))
        assertTrue(Risk.LookAlikeLetters in linkRisks("https://xn--pypal-4ve.com"))
        assertTrue(Risk.HiddenUser in linkRisks("https://paypal.com@evil.example/x"))
        assertEquals(listOf(Risk.BrandLookAlike("paypal")), linkRisks("https://paypal.com.secure-login.example/"))
        assertEquals(listOf(Risk.BrandLookAlike("paypal")), linkRisks("https://paypal-support.example"))
        assertEquals(listOf(Risk.BrandLookAlike("paypal")), linkRisks("https://paypa1.com/login"))
        assertTrue(Risk.BrandLookAlike("irs") in linkRisks("https://irs-refund.example"))
        assertTrue(linkRisks("https://firstpurchase.com").isEmpty())
        assertTrue(Risk.FileDownload in linkRisks("https://x.example/setup.exe"))
        assertTrue(Risk.FileDownload in linkRisks("https://shop.example.co.uk/a.zip?x=1"))
    }

    @Test fun readsEveryKindWeMake() {
        val samples = listOf(
            Payload(kind = Kind.LINK, url = "https://koolhippo.com/menu"),
            Payload(kind = Kind.WIFI, ssid = "Cafe;Hippo", password = "p:a\"ss,word", hidden = true),
            Payload(kind = Kind.EMAIL, email = "a@b.co", subject = "Hi there", message = "A&B"),
            Payload(kind = Kind.PHONE, phone = "+12055550100"),
            Payload(kind = Kind.SMS, phone = "5550100", message = "Hi"),
            Payload(kind = Kind.TEXT, text = "hello 世界"),
            Payload(kind = Kind.PAYMENT, payApp = PayApp.PAYPAL, handle = "HippoCafe", amount = "5.50"),
            Payload(kind = Kind.PAYMENT, payApp = PayApp.CASHAPP, handle = "hippo"),
            Payload(kind = Kind.PAYMENT, payApp = PayApp.VENMO, handle = "hippo-cafe"),
            Payload(kind = Kind.CONTACT, name = "Ana Pérez", org = "Bakery, LLC", phone = "+1 205 555 0100", email = "ana@example.com"),
            ev("2026-12-20", "7:30 pm", "", ""),
            Payload(kind = Kind.LOCATION, address = "1 Main St, Mobile, AL"),
        )
        for (p in samples) {
            val got = inspect(p.encode())
            // A map link reads back as a link (same as the desktop); its code text is identical.
            assertEquals("kind for ${p.kind}", if (p.kind == Kind.LOCATION) Kind.LINK else p.kind, got.kind)
            // A "never-expiring copy" makes the exact same code.
            assertEquals("copy of ${p.kind}", p.encode(), got.payload!!.encode())
        }
        assertEquals(Kind.TEXT, inspect("just words").kind)
    }

    private fun ok(r: Batch.Row) = r.payload!!

    @Test fun batchPlainList() {
        val rows = Batch.parse("koolhippo.com/menu\nhttps://example.com/a\n\nhi@koolhippo.com\n(205) 555-0100\nThanks for visiting!\n")
        assertEquals(5, rows.size)
        assertEquals(Kind.LINK, ok(rows[0]).kind)
        assertEquals("koolhippo.com/menu", rows[0].label)
        assertEquals(Kind.EMAIL, ok(rows[2]).kind)
        assertEquals(Kind.PHONE, ok(rows[3]).kind)
        assertEquals(Kind.TEXT, ok(rows[4]).kind)
        assertEquals(6, rows[4].line)
        val w = Batch.parse("Guest\tWIFI:T:WPA;S:Hippo Guest;P:watermelon42;;")
        assertEquals(Kind.WIFI, ok(w[0]).kind)
        assertEquals("WIFI:T:WPA;S:Hippo Guest;P:watermelon42;;", ok(w[0]).encode())
        val code = "WIFI:T:WPA;S:Guest;P:watermelon42;;"
        for (text in listOf("Name,URL\nHippo Guest,$code\n", "Name,Text\nHippo Guest,$code\n", "$code\n", "Hippo Guest;$code\n")) {
            val r = Batch.parse(text)
            assertEquals(text, 1, r.size)
            assertEquals(text, Kind.WIFI, ok(r[0]).kind)
            assertEquals(text, code, ok(r[0]).encode())
        }
        assertEquals("Hippo Guest", Batch.parse("Name,URL\nHippo Guest,$code\n")[0].label)
    }

    @Test fun batchSpreadsheetPasteAndSwap() {
        val rows = Batch.parse("Table 1\thttps://koolhippo.com/t/1\nTable 2\thttps://koolhippo.com/t/2\n")
        assertEquals(2, rows.size)
        assertEquals("Table 2", rows[1].label)
        assertEquals("https://koolhippo.com/t/2", ok(rows[1]).encode())
        assertEquals("Table 1", Batch.parse("https://koolhippo.com/t/1,Table 1")[0].label)
    }

    @Test fun batchCsvHeadersQuotesWifi() {
        val csv = "Name,Type,SSID,Password,URL\n\"Lobby, front\",wifi,Hippo Guest,watermelon42,\nMenu,,,,\"koolhippo.com/menu\"\nBad,wifi,X,short,\n"
        val rows = Batch.parse(csv)
        assertEquals(3, rows.size)
        assertEquals("Lobby, front", rows[0].label)
        assertEquals("WIFI:T:WPA;S:Hippo Guest;P:watermelon42;;", ok(rows[0]).encode())
        assertEquals(Kind.LINK, ok(rows[1]).kind)
        assertEquals(PayloadError.WIFI_PASSWORD_TOO_SHORT, rows[2].error)
        assertEquals(4, rows[2].line)
    }

    @Test fun batchSemicolonMultiline() {
        val rows = Batch.parse("Nombre;Texto\nNota;\"línea 1\nlínea 2\"\n")
        assertEquals(1, rows.size)
        assertEquals("línea 1\nlínea 2", ok(rows[0]).encode())
    }

    @Test fun batchCapNamesZip() {
        val many = (0 until Batch.MAX_ROWS + 20).joinToString("") { "https://k.com/$it\n" }
        assertEquals(Batch.MAX_ROWS, Batch.parse(many).size)
        assertEquals("007-Table-4-patio.png", Batch.fileName(6, "Table #4 / patio", "png"))
        assertEquals("001.svg", Batch.fileName(0, "///", "svg"))
        val z = Batch.zip(listOf("a.txt" to "hello".toByteArray(), "b/ü.txt" to ByteArray(0)))
        val names = mutableListOf<String>()
        ZipInputStream(ByteArrayInputStream(z)).use { zin -> while (true) { names += (zin.nextEntry ?: break).name } }
        assertEquals(listOf("a.txt", "b/ü.txt"), names)
    }
}

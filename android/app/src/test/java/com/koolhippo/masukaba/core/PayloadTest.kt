// Same cases as the desktop core (core/src/payload.rs) so both apps make identical codes.
package com.koolhippo.masukaba.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class PayloadTest {
    private fun err(p: Payload) = p.errorOrNull()

    @Test fun urlGetsHttps() {
        assertEquals("https://koolhippo.com", normalizeUrl("koolhippo.com"))
        assertEquals("http://a.b/x", normalizeUrl(" http://a.b/x "))
    }

    @Test fun urlRejectsBad() {
        for (bad in listOf("", "hello", "javascript:alert(1)", "ftp://a.b", "a b.com", "data:text/html,x", "https://.com")) {
            try { normalizeUrl(bad); fail(bad) } catch (_: PayloadException) {}
        }
    }

    @Test fun wifiFormatAndEscape() {
        val p = Payload(kind = Kind.WIFI, ssid = "Cafe;Hippo", password = "p:a\"ss,word", hidden = true)
        assertEquals("WIFI:T:WPA;S:Cafe\\;Hippo;P:p\\:a\\\"ss\\,word;H:true;;", p.encode())
        assertEquals("WIFI:T:nopass;S:Guest;;", Payload(kind = Kind.WIFI, ssid = "Guest", password = "x", security = WifiSecurity.OPEN).encode())
    }

    @Test fun wifiValidation() {
        assertEquals(PayloadError.WIFI_PASSWORD_TOO_SHORT, err(Payload(kind = Kind.WIFI, ssid = "a", password = "short")))
        assertEquals(PayloadError.WEP_KEY_LENGTH, err(Payload(kind = Kind.WIFI, ssid = "a", password = "123", security = WifiSecurity.WEP)))
        assertEquals(PayloadError.EMPTY, err(Payload(kind = Kind.WIFI)))
    }

    @Test fun vcard() {
        val s = Payload(kind = Kind.CONTACT, name = "Wes Goris", org = "KoolHippo, LLC", phone = "+1 (205) 555-0100", email = "hi@koolhippo.com").encode()
        assertTrue(s.startsWith("BEGIN:VCARD\r\nVERSION:3.0\r\nN:Goris;Wes;;;\r\nFN:Wes Goris\r\n"))
        assertTrue(s.contains("ORG:KoolHippo\\, LLC\r\n"))
        assertTrue(s.endsWith("END:VCARD"))
    }

    @Test fun emailPhoneSms() {
        assertEquals("mailto:a@b.co?subject=Hi%20there&body=A%26B", Payload(kind = Kind.EMAIL, email = "a@b.co", subject = "Hi there", message = "A&B").encode())
        assertEquals("tel:+12055550100", Payload(kind = Kind.PHONE, phone = "+1 (205) 555-0100").encode())
        assertEquals(PayloadError.BAD_PHONE, err(Payload(kind = Kind.PHONE, phone = "call me")))
        assertEquals("SMSTO:5550100:Hi", Payload(kind = Kind.SMS, phone = "555 0100", message = "Hi").encode())
        assertEquals(PayloadError.BAD_EMAIL, err(Payload(kind = Kind.EMAIL, email = "nope")))
    }

    @Test fun tooLong() {
        assertEquals(PayloadError.TOO_LONG, err(Payload(kind = Kind.TEXT, text = "x".repeat(MAX_BYTES + 1))))
    }
}

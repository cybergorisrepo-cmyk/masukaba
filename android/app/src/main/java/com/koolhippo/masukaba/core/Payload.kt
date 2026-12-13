// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/**
 * What goes inside a QR code. Every kind is a *static* code: the data lives in the
 * picture itself, so it can never expire, be switched off, or be redirected.
 * Same rules and output as the desktop app (core/src/payload.rs).
 */
enum class Kind { LINK, REVIEW, WIFI, CONTACT, EMAIL, PHONE, SMS, TEXT, EVENT, LOCATION, PAYMENT }

/** Payment apps we link to. Masukaba never handles money: the code opens a public page. */
enum class PayApp(val label: String, val takesAmount: Boolean) {
    PAYPAL("PayPal", true), VENMO("Venmo", false), CASHAPP("Cash App", true)
}

enum class WifiSecurity { WPA, WEP, OPEN }

enum class PayloadError {
    EMPTY, BAD_URL, BAD_EMAIL, BAD_PHONE, WIFI_PASSWORD_TOO_SHORT, WEP_KEY_LENGTH, TOO_LONG,
    BAD_DATE, BAD_TIME, END_BEFORE_START, BAD_LOCATION, BAD_HANDLE, BAD_AMOUNT,
}

class PayloadException(val error: PayloadError) : Exception(error.name)

const val MAX_BYTES = 1200

@Serializable
data class Payload(
    val kind: Kind = Kind.LINK,
    val url: String = "",
    val ssid: String = "",
    val password: String = "",
    val security: WifiSecurity = WifiSecurity.WPA,
    val hidden: Boolean = false,
    val name: String = "",
    val org: String = "",
    val title: String = "",
    val phone: String = "",
    val email: String = "",
    val website: String = "",
    val address: String = "",
    val note: String = "",
    val subject: String = "",
    @SerialName("body") val message: String = "",
    val text: String = "",
    // Event (the event's note uses [note], its place [location])
    val eventTitle: String = "",
    val location: String = "",
    val startDate: String = "",
    val startTime: String = "",
    val endDate: String = "",
    val endTime: String = "",
    // Location (also uses [address])
    val lat: String = "",
    val lng: String = "",
    // Payment
    val payApp: PayApp = PayApp.PAYPAL,
    val handle: String = "",
    val amount: String = "",
) {
    /** The exact text stored in the QR code, or a [PayloadException] the person can fix. */
    fun encode(): String {
        val s = when (kind) {
            Kind.LINK, Kind.REVIEW -> normalizeUrl(url)
            Kind.WIFI -> {
                if (ssid.isBlank()) fail(PayloadError.EMPTY)
                val t = when (security) {
                    WifiSecurity.WPA -> {
                        if (password.codePointCount(0, password.length) < 8) fail(PayloadError.WIFI_PASSWORD_TOO_SHORT)
                        "WPA"
                    }
                    WifiSecurity.WEP -> {
                        if (password.toByteArray().size !in setOf(5, 10, 13, 26)) fail(PayloadError.WEP_KEY_LENGTH)
                        "WEP"
                    }
                    WifiSecurity.OPEN -> "nopass"
                }
                buildString {
                    append("WIFI:T:").append(t).append(";S:").append(wifiEscape(ssid)).append(';')
                    if (security != WifiSecurity.OPEN) append("P:").append(wifiEscape(password)).append(';')
                    if (hidden) append("H:true;")
                    append(';')
                }
            }
            Kind.CONTACT -> {
                if (listOf(name, org, phone, email).all { it.isBlank() }) fail(PayloadError.EMPTY)
                if (email.isNotBlank() && !validEmail(email)) fail(PayloadError.BAD_EMAIL)
                val n = name.trim()
                val cut = n.lastIndexOf(' ')
                val (first, last) = if (cut >= 0) n.substring(0, cut) to n.substring(cut + 1) else n to ""
                buildString {
                    append("BEGIN:VCARD\r\nVERSION:3.0\r\n")
                    append("N:${vcardEscape(last)};${vcardEscape(first)};;;\r\n")
                    append("FN:${vcardEscape(if (n.isEmpty()) org.trim() else n)}\r\n")
                    for ((k, v) in listOf("ORG" to org, "TITLE" to title, "TEL;TYPE=CELL" to phone, "EMAIL" to email)) {
                        if (v.isNotBlank()) append("$k:${vcardEscape(v.trim())}\r\n")
                    }
                    if (website.isNotBlank()) append("URL:${vcardEscape(normalizeUrl(website))}\r\n")
                    if (address.isNotBlank()) append("ADR:;;${vcardEscape(address.trim())};;;;\r\n")
                    if (note.isNotBlank()) append("NOTE:${vcardEscape(note.trim())}\r\n")
                    append("END:VCARD")
                }
            }
            Kind.EMAIL -> {
                if (!validEmail(email)) fail(PayloadError.BAD_EMAIL)
                val q = buildList {
                    if (subject.isNotEmpty()) add("subject=${pct(subject)}")
                    if (message.isNotEmpty()) add("body=${pct(message)}")
                }
                "mailto:${email.trim()}" + if (q.isEmpty()) "" else "?" + q.joinToString("&")
            }
            Kind.PHONE -> "tel:${cleanPhone(phone)}"
            Kind.SMS -> {
                val n = cleanPhone(phone)
                if (message.isEmpty()) "SMSTO:$n" else "SMSTO:$n:$message"
            }
            Kind.TEXT -> {
                if (text.isBlank()) fail(PayloadError.EMPTY)
                text
            }
            Kind.EVENT -> encodeEvent(eventTitle, location, startDate, startTime, endDate, endTime, note)
            Kind.LOCATION -> {
                val q = if (lat.isNotBlank() || lng.isNotBlank()) {
                    val la = lat.trim().toDoubleOrNull() ?: fail(PayloadError.BAD_LOCATION)
                    val lo = lng.trim().toDoubleOrNull() ?: fail(PayloadError.BAD_LOCATION)
                    if (la !in -90.0..90.0 || lo !in -180.0..180.0) fail(PayloadError.BAD_LOCATION)
                    "${lat.trim()},${lng.trim()}"
                } else {
                    if (address.isBlank()) fail(PayloadError.EMPTY)
                    address.trim()
                }
                "https://www.google.com/maps/search/?api=1&query=${pct(q)}"
            }
            Kind.PAYMENT -> {
                if (handle.isBlank()) fail(PayloadError.EMPTY)
                val h = cleanHandle(payApp, handle) ?: fail(PayloadError.BAD_HANDLE)
                val a = if (amount.isBlank() || !payApp.takesAmount) null else (cleanAmount(amount) ?: fail(PayloadError.BAD_AMOUNT))
                when (payApp) {
                    PayApp.PAYPAL -> if (a == null) "https://paypal.me/$h" else "https://paypal.me/$h/$a"
                    PayApp.VENMO -> "https://venmo.com/u/$h"
                    PayApp.CASHAPP -> if (a == null) "https://cash.app/\$$h" else "https://cash.app/\$$h/$a"
                }
            }
        }
        if (s.toByteArray(Charsets.UTF_8).size > MAX_BYTES) fail(PayloadError.TOO_LONG)
        return s
    }

    fun encodeOrNull(): String? = try { encode() } catch (_: PayloadException) { null }

    fun errorOrNull(): PayloadError? = try { encode(); null } catch (e: PayloadException) { e.error }

    /** Short human summary for print headlines and the "My codes" list. */
    fun summary(): String = when (kind) {
        Kind.LINK, Kind.REVIEW -> url.trim().removePrefix("https://").removePrefix("http://").trimEnd('/')
        Kind.WIFI -> ssid
        Kind.CONTACT -> name.ifBlank { org }
        Kind.EMAIL -> email
        Kind.PHONE, Kind.SMS -> phone
        Kind.TEXT -> text.take(40)
        Kind.EVENT -> if (startDate.isBlank()) eventTitle else "${eventTitle.trim()} (${startDate.trim()})"
        Kind.LOCATION -> address.ifBlank { "${lat.trim()}, ${lng.trim()}" }
        Kind.PAYMENT -> "${payApp.label} ${cleanHandle(payApp, handle) ?: ""}"
    }

    companion object {
        fun empty(kind: Kind) = Payload(kind = kind)
    }
}

private fun fail(e: PayloadError): Nothing = throw PayloadException(e)

/** Adds https:// when left out; rejects things that are not web links. */
fun normalizeUrl(raw: String): String {
    val u = raw.trim()
    if (u.isEmpty()) fail(PayloadError.EMPTY)
    if (u.any { it.isWhitespace() }) fail(PayloadError.BAD_URL)
    val lower = u.lowercase()
    val full = when {
        lower.startsWith("https://") || lower.startsWith("http://") -> u
        "://" in lower || lower.startsWith("javascript:") || lower.startsWith("data:") -> fail(PayloadError.BAD_URL)
        else -> "https://$u"
    }
    val host = full.split('/').getOrElse(2) { "" }.substringAfterLast('@').substringBefore(':')
    if (host.isEmpty() || '.' !in host || host.startsWith('.') || host.endsWith('.')) fail(PayloadError.BAD_URL)
    return full
}

fun wifiEscape(s: String) = buildString {
    for (c in s) {
        if (c in "\\;,:\"") append('\\')
        append(c)
    }
}

fun vcardEscape(s: String) =
    s.replace("\\", "\\\\").replace(";", "\\;").replace(",", "\\,").replace("\r\n", "\\n").replace("\n", "\\n")

private fun validEmail(e: String): Boolean {
    val t = e.trim()
    val at = t.indexOf('@')
    if (at <= 0 || t.any { it.isWhitespace() }) return false
    val dom = t.substring(at + 1)
    return '.' in dom && !dom.startsWith('.') && !dom.endsWith('.') && '@' !in dom
}

private fun cleanPhone(n: String): String {
    val sb = StringBuilder()
    n.trim().forEachIndexed { i, c ->
        when {
            c.isDigit() && c in '0'..'9' -> sb.append(c)
            c == '+' && i == 0 -> sb.append(c)
            c in " -()." -> {}
            else -> fail(PayloadError.BAD_PHONE)
        }
    }
    if (sb.toString().trimStart('+').length < 3) fail(PayloadError.BAD_PHONE)
    return sb.toString()
}

internal fun pct(s: String) = buildString {
    for (b in s.toByteArray(Charsets.UTF_8)) {
        val c = b.toInt() and 0xff
        if ((c in 'a'.code..'z'.code) || (c in 'A'.code..'Z'.code) || (c in '0'.code..'9'.code) || c.toChar() in "-_.~") {
            append(c.toChar())
        } else {
            append('%').append(String.format(java.util.Locale.ROOT, "%02X", c))
        }
    }
}

/** YYYY-MM-DD (also YYYY/MM/DD) -> (y, m, d), or null. */
fun parseDate(s: String): Triple<Int, Int, Int>? {
    val p = s.trim().replace('/', '-').split('-')
    if (p.size != 3) return null
    val y = p[0].toIntOrNull() ?: return null
    val m = p[1].toIntOrNull() ?: return null
    val d = p[2].toIntOrNull() ?: return null
    if (y !in 1900..2200 || m !in 1..12 || d < 1 || d > daysInMonth(y, m)) return null
    return Triple(y, m, d)
}

/** HH:MM (24 h) or "7:30 pm" -> (h, m), or null. */
fun parseTime(s: String): Pair<Int, Int>? {
    var t = s.trim().lowercase()
    var pm = false
    var am = false
    if (t.endsWith("pm")) { pm = true; t = t.removeSuffix("pm").trim() } else if (t.endsWith("am")) { am = true; t = t.removeSuffix("am").trim() }
    val parts = t.split(':')
    if (parts.size > 2) return null
    val h0 = parts[0].trim().toIntOrNull() ?: return null
    val m = if (parts.size == 2) parts[1].trim().toIntOrNull() ?: return null else 0
    if (m !in 0..59) return null
    val h = if (pm || am) {
        if (h0 !in 1..12) return null
        (h0 % 12) + if (pm) 12 else 0
    } else h0
    if (h !in 0..23) return null
    return h to m
}

private fun daysInMonth(y: Int, m: Int) = when (m) {
    1, 3, 5, 7, 8, 10, 12 -> 31
    4, 6, 9, 11 -> 30
    else -> if ((y % 4 == 0 && y % 100 != 0) || y % 400 == 0) 29 else 28
}

private fun nextDay(d: Triple<Int, Int, Int>): Triple<Int, Int, Int> {
    val (y, m, day) = d
    return when {
        day < daysInMonth(y, m) -> Triple(y, m, day + 1)
        m < 12 -> Triple(y, m + 1, 1)
        else -> Triple(y + 1, 1, 1)
    }
}

private fun cmp(a: Triple<Int, Int, Int>, b: Triple<Int, Int, Int>) =
    compareValuesBy(a, b, { it.first }, { it.second }, { it.third })

private fun icsEscape(s: String) =
    s.trim().replace("\\", "\\\\").replace(";", "\\;").replace(",", "\\,").replace("\r\n", "\\n").replace("\n", "\\n")

private fun encodeEvent(title: String, location: String, sd0: String, st0: String, ed0: String, et0: String, note: String): String {
    if (title.isBlank() || sd0.isBlank()) fail(PayloadError.EMPTY)
    val sd = parseDate(sd0) ?: fail(PayloadError.BAD_DATE)
    val ed = if (ed0.isBlank()) sd else parseDate(ed0) ?: fail(PayloadError.BAD_DATE)
    fun ymd(d: Triple<Int, Int, Int>) = String.format(java.util.Locale.ROOT, "%04d%02d%02d", d.first, d.second, d.third)
    return buildString {
        append("BEGIN:VEVENT\r\n")
        append("SUMMARY:${icsEscape(title)}\r\n")
        if (st0.isBlank()) {
            if (cmp(ed, sd) < 0) fail(PayloadError.END_BEFORE_START)
            append("DTSTART;VALUE=DATE:${ymd(sd)}\r\n")
            append("DTEND;VALUE=DATE:${ymd(nextDay(ed))}\r\n")
        } else {
            val st = parseTime(st0) ?: fail(PayloadError.BAD_TIME)
            val et = if (et0.isBlank()) (if (st.first < 23) (st.first + 1) to st.second else 23 to 59) else parseTime(et0) ?: fail(PayloadError.BAD_TIME)
            val c = cmp(ed, sd)
            if (c < 0 || (c == 0 && compareValuesBy(et, st, { it.first }, { it.second }) < 0)) fail(PayloadError.END_BEFORE_START)
            append("DTSTART:${ymd(sd)}T" + String.format(java.util.Locale.ROOT, "%02d%02d00", st.first, st.second) + "\r\n")
            append("DTEND:${ymd(ed)}T" + String.format(java.util.Locale.ROOT, "%02d%02d00", et.first, et.second) + "\r\n")
        }
        if (location.isNotBlank()) append("LOCATION:${icsEscape(location)}\r\n")
        if (note.isNotBlank()) append("DESCRIPTION:${icsEscape(note)}\r\n")
        append("END:VEVENT")
    }
}

/** Drops a leading @ or $, a pasted profile URL and spaces. Null when not a valid handle. */
fun cleanHandle(app: PayApp, raw: String): String? {
    var h = raw.trim()
    for (prefix in listOf("https://", "http://", "www.", "paypal.me/", "paypal.com/paypalme/", "account.venmo.com/u/", "venmo.com/u/", "venmo.com/", "cash.app/")) {
        if (h.startsWith(prefix, ignoreCase = true)) h = h.substring(prefix.length)
    }
    h = h.trimStart('@', '$').trimEnd('/')
    val max = if (app == PayApp.VENMO) 30 else 20
    val ok = h.isNotEmpty() && h.length <= max && h.all { it in 'a'..'z' || it in 'A'..'Z' || it in '0'..'9' || it == '-' || it == '_' }
    return if (ok) h else null
}

/** "12", "12.5", "$12.50", "1,250" -> "12.50"; null for zero, negatives or more than 2 decimals. */
fun cleanAmount(raw: String): String? {
    val a = raw.trim().trimStart('$').replace(",", "")
    if (a.isEmpty() || !a.all { it.isDigit() || it == '.' }) return null
    val parts = a.split('.')
    if (parts.size > 2) return null
    val whole = parts[0]
    val frac = parts.getOrElse(1) { "" }
    if ((whole.isEmpty() && frac.isEmpty()) || frac.length > 2 || whole.length > 7) return null
    val cents = ((whole.ifEmpty { "0" }) + frac.padEnd(2, '0')).toLongOrNull() ?: return null
    return if (cents > 0) String.format(java.util.Locale.ROOT, "%d.%02d", cents / 100, cents % 100) else null
}

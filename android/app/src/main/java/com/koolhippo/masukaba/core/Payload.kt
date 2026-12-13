// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

/**
 * What goes inside a QR code. Every kind is a *static* code: the data lives in the
 * picture itself, so it can never expire, be switched off, or be redirected.
 * Same rules and output as the desktop app (core/src/payload.rs).
 */
enum class Kind { LINK, REVIEW, WIFI, CONTACT, EMAIL, PHONE, SMS, TEXT }

enum class WifiSecurity { WPA, WEP, OPEN }

enum class PayloadError { EMPTY, BAD_URL, BAD_EMAIL, BAD_PHONE, WIFI_PASSWORD_TOO_SHORT, WEP_KEY_LENGTH, TOO_LONG }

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

private fun pct(s: String) = buildString {
    for (b in s.toByteArray(Charsets.UTF_8)) {
        val c = b.toInt() and 0xff
        if ((c in 'a'.code..'z'.code) || (c in 'A'.code..'Z'.code) || (c in '0'.code..'9'.code) || c.toChar() in "-_.~") {
            append(c.toChar())
        } else {
            append('%').append(String.format("%02X", c))
        }
    }
}

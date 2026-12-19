// Kodzy - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

/**
 * Reading what is inside a QR code, and spotting links that deserve a second look.
 * Fully offline: links are never visited. Same rules as the desktop (core/src/inspect.rs).
 */
sealed class Risk {
    data object NotHttps : Risk()
    data object IpAddress : Risk()
    data object LookAlikeLetters : Risk()
    data object ShortLink : Risk()
    data object DynamicQrService : Risk()
    data object HiddenUser : Risk()
    data class BrandLookAlike(val brand: String) : Risk()
    data object FileDownload : Risk()
    data object OddScheme : Risk()

    /** Signs of a trick (as opposed to just "can expire" or "not https"). */
    val tricky: Boolean get() = this !is ShortLink && this !is DynamicQrService && this !is NotHttps
}

data class Inspected(val text: String, val payload: Payload?, val risks: List<Risk>) {
    val kind: Kind get() = payload?.kind ?: Kind.TEXT
}

private val SHORTENERS = listOf(
    "bit.ly", "tinyurl.com", "t.co", "goo.gl", "is.gd", "v.gd", "ow.ly", "buff.ly", "rebrand.ly", "cutt.ly",
    "shorturl.at", "tiny.cc", "rb.gy", "s.id", "t.ly", "bl.ink", "shorte.st", "adf.ly", "tr.im", "lnkd.in",
)
private val DYNAMIC_QR = listOf(
    "qrco.de", "qr-code-generator.com", "l.ead.me", "qr1.be", "me-qr.com", "qr.page", "qrfy.io", "qrfy.com",
    "scnv.io", "flow.page", "flowcode.com", "uqr.me", "qrs.ly", "q-r.to", "qrcodechimp.com", "qrcg.link",
)
private val BRANDS = listOf(
    "paypal" to listOf("paypal.com", "paypal.me"),
    "apple" to listOf("apple.com", "icloud.com"),
    "google" to listOf("google.com", "goo.gl", "g.page", "youtube.com"),
    "microsoft" to listOf("microsoft.com", "live.com", "office.com"),
    "amazon" to listOf("amazon.com", "amazon.co.uk", "amazon.ca", "amzn.to"),
    "facebook" to listOf("facebook.com", "fb.com", "fb.me"),
    "instagram" to listOf("instagram.com"),
    "netflix" to listOf("netflix.com"),
    "venmo" to listOf("venmo.com"),
    "cashapp" to listOf("cash.app", "cashapp.com"),
    "wellsfargo" to listOf("wellsfargo.com"),
    "chase" to listOf("chase.com"),
    "bankofamerica" to listOf("bankofamerica.com"),
    "usps" to listOf("usps.com"),
    "fedex" to listOf("fedex.com"),
    "irs" to listOf("irs.gov"),
    "coinbase" to listOf("coinbase.com"),
)
private val RISKY_FILES = listOf(
    ".exe", ".msi", ".apk", ".bat", ".cmd", ".scr", ".ps1", ".vbs", ".js", ".jar", ".dmg", ".pkg", ".zip", ".rar",
    ".7z", ".iso",
)

private data class UrlParts(val scheme: String, val userinfo: Boolean, val host: String, val path: String)

private fun splitUrl(url: String): UrlParts? {
    val i = url.indexOf("://")
    if (i < 0) return null
    val scheme = url.substring(0, i).lowercase()
    val rest = url.substring(i + 3)
    val end = rest.indexOfFirst { it == '/' || it == '?' || it == '#' }.let { if (it < 0) rest.length else it }
    val authority = rest.substring(0, end)
    val path = rest.substring(end)
    val at = authority.lastIndexOf('@')
    val hostPort = if (at >= 0) authority.substring(at + 1) else authority
    val host = if (hostPort.startsWith("[")) hostPort.substring(1).substringBefore(']') else hostPort.substringBefore(':')
    return UrlParts(scheme, at >= 0, host.trimEnd('.').lowercase(), path)
}

private fun onDomain(host: String, d: String) = host == d || host.endsWith(".$d")

/** Warning signs for a web link. Empty means nothing obvious, not "safe". */
fun linkRisks(url0: String): List<Risk> {
    val url = url0.trim()
    val lower = url.lowercase()
    val out = mutableListOf<Risk>()
    if (!(lower.startsWith("http://") || lower.startsWith("https://"))) {
        if ((':' in lower && "://" !in lower) || lower.startsWith("file://")) out += Risk.OddScheme
        return out
    }
    val u = splitUrl(url) ?: return out
    if (u.scheme == "http") out += Risk.NotHttps
    if (u.userinfo) out += Risk.HiddenUser
    val host = u.host
    val isIp = (host.split('.').size == 4 && host.split('.').all { p -> p.toIntOrNull()?.let { it in 0..255 } == true }) ||
        (':' in host && host.all { it.isDigit() || it in "abcdef:" })
    if (isIp) out += Risk.IpAddress
    if (host.split('.').any { it.startsWith("xn--") } || host.any { it.code > 127 }) out += Risk.LookAlikeLetters
    if (SHORTENERS.any { onDomain(host, it) }) out += Risk.ShortLink
    if (DYNAMIC_QR.any { onDomain(host, it) }) out += Risk.DynamicQrService
    if (!isIp) {
        val squashed = host.filter { it in 'a'..'z' || it in '0'..'9' || it == '.' }
        // Scam links often swap letters for digits that look alike ("paypa1", "g00gle").
        fun unswap(s: String) = s.replace('0', 'o').replace('1', 'l')
        val swapped = unswap(squashed)
        for ((brand, domains) in BRANDS) {
            val official = domains.any { onDomain(host, it) }
            if (!official && (squashed.split('.').any { brand in it } || swapped.split('.').any { brand in it })) {
                val whole = host.split('.', '-').any { it == brand || unswap(it) == brand }
                if (brand.length >= 6 || whole) {
                    out += Risk.BrandLookAlike(brand)
                    break
                }
            }
        }
    }
    val path = u.path.substringBefore('?').substringBefore('#').lowercase()
    if (RISKY_FILES.any { path.endsWith(it) }) out += Risk.FileDownload
    return out
}

fun inspect(text: String): Inspected {
    val p = parseScanned(text)
    val risks = when {
        p != null && (p.kind == Kind.LINK || p.kind == Kind.REVIEW) -> linkRisks(p.url)
        p != null && p.kind == Kind.CONTACT && p.website.isNotBlank() -> linkRisks(p.website)
        p == null && ("://" in text || text.trim().lowercase().startsWith("javascript:")) -> linkRisks(text)
        else -> emptyList()
    }
    return Inspected(text, p, risks)
}

private fun pctDecode(s: String): String {
    val out = java.io.ByteArrayOutputStream()
    var i = 0
    val b = s.toByteArray(Charsets.UTF_8)
    while (i < b.size) {
        val c = b[i].toInt().toChar()
        if (c == '%' && i + 2 < b.size) {
            val v = s.substring(i + 1, i + 3).toIntOrNull(16)
            if (v != null && s.length == b.size) {
                out.write(v); i += 3; continue
            }
        }
        out.write(if (c == '+') ' '.code else b[i].toInt())
        i++
    }
    return out.toString("UTF-8")
}

private fun fields(body: String): Map<String, String> {
    val out = LinkedHashMap<String, String>()
    val cur = StringBuilder()
    var esc = false
    fun flush() {
        val t = cur.toString()
        val k = t.substringBefore(':', "")
        if (':' in t) out.putIfAbsent(k.uppercase(), t.substringAfter(':'))
        cur.clear()
    }
    for (c in body) {
        when {
            esc -> { cur.append(c); esc = false }
            c == '\\' -> esc = true
            c == ';' -> flush()
            else -> cur.append(c)
        }
    }
    flush()
    return out
}

private fun unfold(text: String): Map<String, String> {
    val lines = mutableListOf<StringBuilder>()
    for (raw in text.split('\n')) {
        val l = raw.trimEnd('\r')
        if ((l.startsWith(" ") || l.startsWith("\t")) && lines.isNotEmpty()) lines.last().append(l.substring(1)) else lines += StringBuilder(l)
    }
    val out = LinkedHashMap<String, String>()
    for (l in lines) {
        val t = l.toString()
        if (':' !in t) continue
        val key = t.substringBefore(':').substringBefore(';').uppercase()
        val v = t.substringAfter(':').replace("\\n", "\n").replace("\\N", "\n").replace("\\,", ",").replace("\\;", ";").replace("\\\\", "\\")
        out.putIfAbsent(key, v)
    }
    return out
}

private fun icalDateTime(v0: String): Pair<String, String> {
    val v = v0.trim().trimEnd('Z')
    val d = v.substringBefore('T')
    val t = if ('T' in v) v.substringAfter('T') else ""
    val date = if (d.length == 8) "${d.substring(0, 4)}-${d.substring(4, 6)}-${d.substring(6, 8)}" else d
    val time = if (t.length >= 4) "${t.substring(0, 2)}:${t.substring(2, 4)}" else ""
    return date to time
}

private fun parseScanned(text: String): Payload? {
    val t = text.trim()
    val lower = t.lowercase()
    if (lower.startsWith("https://") || lower.startsWith("http://")) {
        splitUrl(t)?.let { u ->
            val segs = u.path.trimStart('/').substringBefore('?').split('/')
            val first = segs.getOrElse(0) { "" }
            val second = segs.getOrElse(1) { "" }
            when (u.host.removePrefix("www.")) {
                "paypal.me" -> if (first.isNotEmpty()) return Payload(kind = Kind.PAYMENT, payApp = PayApp.PAYPAL, handle = first, amount = second)
                "cash.app" -> if (first.startsWith("$")) return Payload(kind = Kind.PAYMENT, payApp = PayApp.CASHAPP, handle = first.trimStart('$'), amount = second)
                "venmo.com" -> if (first == "u") return Payload(kind = Kind.PAYMENT, payApp = PayApp.VENMO, handle = second)
            }
        }
        return Payload(kind = Kind.LINK, url = t)
    }
    if (lower.startsWith("wifi:")) {
        val f = fields(t.substring(5))
        val sec = when (f["T"]?.uppercase()) {
            "WEP" -> WifiSecurity.WEP
            null, "", "NOPASS" -> WifiSecurity.OPEN
            else -> WifiSecurity.WPA
        }
        return Payload(kind = Kind.WIFI, ssid = f["S"] ?: "", password = f["P"] ?: "", security = sec, hidden = f["H"].equals("true", true))
    }
    if (lower.startsWith("mailto:")) {
        val rest = t.substring(7)
        val to = rest.substringBefore('?')
        var subject = ""
        var body = ""
        if ('?' in rest) for (kv in rest.substringAfter('?').split('&')) {
            when (kv.substringBefore('=').lowercase()) {
                "subject" -> subject = pctDecode(kv.substringAfter('='))
                "body" -> body = pctDecode(kv.substringAfter('='))
            }
        }
        return Payload(kind = Kind.EMAIL, email = pctDecode(to), subject = subject, message = body)
    }
    if (lower.startsWith("tel:")) return Payload(kind = Kind.PHONE, phone = t.substring(4))
    if (lower.startsWith("smsto:") || lower.startsWith("sms:")) {
        val rest = t.substringAfter(':')
        val number = rest.substringBefore(':')
        return if ('?' in number) {
            val body = number.substringAfter('?').split('&').firstOrNull { it.startsWith("body=") }?.let { pctDecode(it.substring(5)) } ?: ""
            Payload(kind = Kind.SMS, phone = number.substringBefore('?'), message = body)
        } else {
            Payload(kind = Kind.SMS, phone = number, message = if (':' in rest) rest.substringAfter(':') else "")
        }
    }
    if (lower.startsWith("begin:vcard")) {
        val l = unfold(t)
        val fn = l["FN"]?.trim().orEmpty()
        val name = fn.ifEmpty {
            val n = l["N"].orEmpty().split(';')
            "${n.getOrElse(1) { "" }} ${n.getOrElse(0) { "" }}".trim()
        }
        return Payload(
            kind = Kind.CONTACT, name = name, org = l["ORG"].orEmpty().replace(';', ' ').trim(), title = l["TITLE"].orEmpty().trim(),
            phone = l["TEL"].orEmpty().trim(), email = l["EMAIL"].orEmpty().trim(), website = l["URL"].orEmpty().trim(),
            address = l["ADR"].orEmpty().split(';').filter { it.isNotBlank() }.joinToString(", "), note = l["NOTE"].orEmpty().trim(),
        )
    }
    if ("begin:vevent" in lower) {
        val l = unfold(t)
        val (sd, st) = icalDateTime(l["DTSTART"].orEmpty())
        var (ed, et) = icalDateTime(l["DTEND"].orEmpty())
        if (st.isEmpty() && ed.isNotEmpty()) {
            val s = parseDate(sd)
            val e = parseDate(ed)
            if (s != null && e != null && compareValuesBy(e, s, { it.first }, { it.second }, { it.third }) > 0) {
                val c = java.util.Calendar.getInstance()
                c.clear(); c.set(e.first, e.second - 1, e.third); c.add(java.util.Calendar.DAY_OF_MONTH, -1)
                ed = String.format(java.util.Locale.ROOT, "%04d-%02d-%02d", c.get(java.util.Calendar.YEAR), c.get(java.util.Calendar.MONTH) + 1, c.get(java.util.Calendar.DAY_OF_MONTH))
            }
        }
        return Payload(
            kind = Kind.EVENT, eventTitle = l["SUMMARY"].orEmpty().trim(), location = l["LOCATION"].orEmpty().trim(),
            startDate = sd, startTime = st, endDate = ed, endTime = et, note = l["DESCRIPTION"].orEmpty().trim(),
        )
    }
    if (lower.startsWith("geo:")) {
        val p = t.substring(4).substringBefore('?').substringBefore(';').split(',')
        return Payload(kind = Kind.LOCATION, lat = p.getOrElse(0) { "" }, lng = p.getOrElse(1) { "" })
    }
    return if (t.isEmpty()) null else Payload(kind = Kind.TEXT, text = t)
}

// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

import java.io.ByteArrayOutputStream
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

/**
 * Many codes at once from a pasted list, spreadsheet cells or a CSV file.
 * Same rules as the desktop (core/src/batch.rs): tab, comma or semicolon separated,
 * quoted cells, an optional header row in several languages, at most [MAX_ROWS] codes.
 */
object Batch {
    const val MAX_ROWS = 500
    private const val BOM = 0xFEFF.toChar()

    /** [payload] is null when the row needs a fix; [error] says why. */
    data class Row(val line: Int, val label: String, val payload: Payload?, val error: PayloadError?)

    private enum class Col { LABEL, TYPE, URL, TEXT, PHONE, EMAIL, SSID, PASSWORD, SECURITY, MESSAGE, SUBJECT }

    private fun splitLine(line: String, delim: Char): List<String> {
        val out = mutableListOf<String>()
        val cur = StringBuilder()
        var quoted = false
        var i = 0
        while (i < line.length) {
            val c = line[i]
            if (quoted) {
                if (c == '"') {
                    if (i + 1 < line.length && line[i + 1] == '"') { cur.append('"'); i++ } else quoted = false
                } else cur.append(c)
            } else if (c == '"' && cur.isBlank()) {
                cur.clear(); quoted = true
            } else if (c == delim) {
                out.add(cur.toString().trim()); cur.clear()
            } else cur.append(c)
            i++
        }
        out.add(cur.toString().trim())
        return out
    }

    private fun records(text: String): List<Pair<Int, String>> {
        val out = mutableListOf<Pair<Int, String>>()
        val cur = StringBuilder()
        var quotes = 0
        var start = 1
        for ((i, line) in text.lines().withIndex()) {
            if (cur.isEmpty()) start = i + 1 else cur.append('\n')
            cur.append(line)
            quotes += line.count { it == '"' }
            if (quotes % 2 == 0) { out.add(start to cur.toString()); cur.clear(); quotes = 0 }
        }
        if (cur.isNotEmpty()) out.add(start to cur.toString())
        return out
    }

    private fun header(cell: String): Col? = when (cell.trim().lowercase(Locale.ROOT).trim { !it.isLetterOrDigit() }) {
        "name", "label", "title", "item", "nombre", "nom", "etiqueta", "étiquette" -> Col.LABEL
        "type", "kind", "tipo" -> Col.TYPE
        "url", "link", "website", "web", "site", "enlace", "lien" -> Col.URL
        "text", "content", "data", "texto", "texte" -> Col.TEXT
        "phone", "tel", "telephone", "teléfono", "telefone", "téléphone" -> Col.PHONE
        "email", "e-mail", "mail", "correo" -> Col.EMAIL
        "ssid", "network", "wifi", "wi-fi", "red", "réseau" -> Col.SSID
        "password", "pass", "contraseña", "mot de passe", "senha" -> Col.PASSWORD
        "security", "seguridad", "sécurité" -> Col.SECURITY
        "message", "sms", "mensaje" -> Col.MESSAGE
        "subject", "asunto", "sujet" -> Col.SUBJECT
        else -> null
    }

    private fun looksLikeEmail(s0: String): Boolean {
        val s = s0.trim()
        val at = s.indexOf('@')
        return ' ' !in s && at > 0 && '.' in s.substring(at + 1)
    }

    private fun looksLikePhone(s: String) =
        s.count { it in '0'..'9' } >= 7 && s.trim().all { it in '0'..'9' || it in " +-()." }

    private fun looksLikeUrl(s0: String): Boolean {
        val s = s0.trim()
        val l = s.lowercase(Locale.ROOT)
        if (l.startsWith("http://") || l.startsWith("https://")) return true
        if (' ' in s || '@' in s || '.' !in s) return false
        val tld = s.substringBefore('/').substringAfterLast('.')
        return tld.length >= 2 && tld.all { it in 'a'..'z' || it in 'A'..'Z' }
    }

    /** What a single cell most likely is. */
    fun guess(content: String): Payload {
        val c = content.trim()
        val up = c.uppercase(Locale.ROOT)
        if (up.startsWith("WIFI:") || up.startsWith("BEGIN:")) {
            // A ready-made Wi-Fi, contact or event code keeps its kind if it makes the same code.
            return inspect(c).payload?.takeIf { it.encodeOrNull() == c } ?: Payload(kind = Kind.TEXT, text = c)
        }
        return when {
            looksLikeEmail(c) -> Payload(kind = Kind.EMAIL, email = c)
            looksLikeUrl(c) -> Payload(kind = Kind.LINK, url = c)
            looksLikePhone(c) -> Payload(kind = Kind.PHONE, phone = c)
            else -> Payload(kind = Kind.TEXT, text = c)
        }
    }

    private fun kindFrom(cell: String): Kind? = when (cell.trim().lowercase(Locale.ROOT)) {
        "link", "url", "website", "menu" -> Kind.LINK
        "review" -> Kind.REVIEW
        "wifi", "wi-fi" -> Kind.WIFI
        "text" -> Kind.TEXT
        "phone", "tel" -> Kind.PHONE
        "email", "e-mail" -> Kind.EMAIL
        "sms", "text message" -> Kind.SMS
        else -> null
    }

    private fun Payload.strong() = kind == Kind.LINK || kind == Kind.EMAIL || kind == Kind.PHONE

    fun parse(text0: String): List<Row> {
        val text = text0.trimStart(BOM)
        val recs = records(text)
        // Ready-made Wi-Fi/contact/event codes use ';' inside them: leave them out when
        // guessing which character separates the columns.
        val sample = recs.take(5).joinToString("\n") { (_, r) -> r.substring(0, codeStart(r) ?: r.length) }
        val delim = when {
            '\t' in sample -> '\t'
            ',' !in sample && ';' in sample -> ';'
            else -> ','
        }
        val rows = mutableListOf<Row>()
        var cols: List<Col?>? = null
        for ((idx, rec) in recs.withIndex()) {
            val (lineNo, r) = rec
            if (r.isBlank()) continue
            var cells = splitLine(r, delim)
            // With ';' columns, glue a ready-made code back together if it got split.
            if (delim == ';') {
                val i = cells.indexOfFirst { isCode(it) }
                if (i >= 0) cells = cells.take(i) + cells.drop(i).joinToString(";")
            }
            if (idx == 0 || (cols == null && rows.isEmpty())) {
                val h = cells.map { header(it) }
                val known = h.count { it != null }
                if (known >= 1 && known * 2 >= cells.size && h.any { it != Col.LABEL }) { cols = h; continue }
            }
            if (rows.size >= MAX_ROWS) break
            val (label, payload) = cols?.let { fromColumns(it, cells) } ?: run {
                var (label, content) = when (cells.size) {
                    0 -> return@run null
                    1 -> "" to cells[0]
                    else -> cells[0] to cells.drop(1).joinToString(delim.toString())
                }
                if (label.isNotEmpty() && !guess(content).strong() && guess(label).strong()) {
                    val t = label; label = content; content = t
                }
                if (content.isBlank()) null else label to guess(content)
            } ?: continue
            val err = payload.errorOrNull()
            rows.add(Row(lineNo, label.ifBlank { payload.summary() }, if (err == null) payload else null, err))
        }
        return rows
    }

    /** Where a ready-made code (WIFI:, BEGIN:VCARD, BEGIN:VEVENT) starts in a line. */
    private fun codeStart(line: String): Int? {
        val up = line.uppercase(Locale.ROOT)
        return listOf(up.indexOf("WIFI:"), up.indexOf("BEGIN:")).filter { it >= 0 }.minOrNull()
    }

    private fun isCode(cell: String) = codeStart(cell.trim()) == 0

    private fun fromColumns(h: List<Col?>, cells: List<String>): Pair<String, Payload> {
        fun get(want: Col) = h.zip(cells).firstOrNull { (c, v) -> c == want && v.isNotBlank() }?.second ?: ""
        // A ready-made code in any content column (url, text...) is used as it is.
        h.zip(cells).firstOrNull { (c, v) -> c != Col.LABEL && c != Col.TYPE && isCode(v) }?.let { return get(Col.LABEL) to guess(it.second) }
        val url = get(Col.URL)
        val ssid = get(Col.SSID)
        val email = get(Col.EMAIL)
        val phone = get(Col.PHONE)
        val text = get(Col.TEXT)
        val kind = kindFrom(get(Col.TYPE)) ?: when {
            ssid.isNotEmpty() -> Kind.WIFI
            url.isNotEmpty() -> Kind.LINK
            email.isNotEmpty() -> Kind.EMAIL
            phone.isNotEmpty() && get(Col.MESSAGE).isNotEmpty() -> Kind.SMS
            phone.isNotEmpty() -> Kind.PHONE
            else -> Kind.TEXT
        }
        val p = when (kind) {
            Kind.LINK, Kind.REVIEW -> Payload(kind = kind, url = url.ifEmpty { text })
            Kind.WIFI -> {
                val password = get(Col.PASSWORD)
                val sec = get(Col.SECURITY).lowercase(Locale.ROOT)
                val security = when {
                    "wep" in sec -> WifiSecurity.WEP
                    password.isEmpty() || "open" in sec || "none" in sec || "nopass" in sec -> WifiSecurity.OPEN
                    else -> WifiSecurity.WPA
                }
                Payload(kind = Kind.WIFI, ssid = ssid, password = password, security = security)
            }
            Kind.EMAIL -> Payload(kind = Kind.EMAIL, email = email, subject = get(Col.SUBJECT), message = get(Col.MESSAGE))
            Kind.PHONE -> Payload(kind = Kind.PHONE, phone = phone)
            Kind.SMS -> Payload(kind = Kind.SMS, phone = phone, message = get(Col.MESSAGE))
            else -> Payload(
                kind = Kind.TEXT,
                text = text.ifEmpty { h.zip(cells).firstOrNull { (c, v) -> c != Col.LABEL && c != Col.TYPE && v.isNotEmpty() }?.second ?: "" },
            )
        }
        return get(Col.LABEL) to p
    }

    /** "001-front-door.png": numbered so files keep the list's order. */
    fun fileName(index: Int, label: String, ext: String): String {
        var s = label.map { if (it.isLetterOrDigit()) it else '-' }.joinToString("")
        while ("--" in s) s = s.replace("--", "-")
        s = s.trim('-').take(40)
        val num = String.format(Locale.ROOT, "%03d", index + 1)
        return if (s.isEmpty()) "$num.$ext" else "$num-$s.$ext"
    }

    fun zip(files: List<Pair<String, ByteArray>>): ByteArray {
        val bytes = ByteArrayOutputStream()
        ZipOutputStream(bytes).use { z ->
            for ((name, data) in files) {
                z.putNextEntry(ZipEntry(name))
                z.write(data)
                z.closeEntry()
            }
        }
        return bytes.toByteArray()
    }
}

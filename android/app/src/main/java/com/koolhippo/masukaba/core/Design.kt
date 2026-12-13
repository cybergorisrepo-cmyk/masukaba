// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import java.io.File

/** One saved design ("My codes"). [logoPng] is base64 PNG. */
@Serializable
data class Design(
    val id: Long = System.currentTimeMillis(),
    val name: String = "",
    val payload: Payload = Payload(),
    val style: Style = Style(),
    val logoPng: String? = null,
) {
    fun logoBytes(): ByteArray? = logoPng?.let { runCatching { java.util.Base64.getDecoder().decode(it) }.getOrNull() }
}

/** Saved colors, dots and logo, applied in one tap. [logoPng] is base64 PNG. */
@Serializable
data class BrandKit(
    val name: String = "",
    val style: Style = Style(),
    val logoPng: String? = null,
) {
    fun logoBytes(): ByteArray? = logoPng?.let { runCatching { java.util.Base64.getDecoder().decode(it) }.getOrNull() }
}

enum class ThemeChoice { SYSTEM, LIGHT, DARK }

@Serializable
data class Library(
    val schema: Int = SCHEMA,
    val codes: List<Design> = emptyList(),
    val kits: List<BrandKit> = emptyList(),
    val theme: ThemeChoice = ThemeChoice.SYSTEM,
) {
    companion object {
        const val SCHEMA = 1
    }
}

/**
 * Saved codes live in the app's private storage as one JSON file. Writes are atomic with
 * a backup copy, so a crash or a dead battery can't eat the list. Never throws on load.
 */
class Store(private val dir: File) {
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true; prettyPrint = false }
    private val file get() = File(dir, "codes.json")
    private val bak get() = File(dir, "codes.json.bak")

    /** Returns the library and, if something had to be repaired, a note for the log. */
    fun load(): Pair<Library, String?> {
        read(file)?.let { return it to null }
        if (!file.exists()) return Library() to null
        read(bak)?.let { return it to "restored from backup" }
        val aside = File(dir, "codes.damaged-${System.currentTimeMillis()}.json")
        file.renameTo(aside)
        return Library() to "damaged file set aside as ${aside.name}"
    }

    private fun read(f: File): Library? =
        if (!f.exists()) null else runCatching { json.decodeFromString(Library.serializer(), f.readText()) }.getOrNull()

    fun save(lib: Library) {
        dir.mkdirs()
        val tmp = File(dir, "codes.json.tmp")
        tmp.writeText(json.encodeToString(Library.serializer(), lib.copy(schema = Library.SCHEMA)))
        if (file.exists()) file.copyTo(bak, overwrite = true)
        if (!tmp.renameTo(file)) {
            file.delete()
            check(tmp.renameTo(file)) { "could not replace codes.json" }
        }
    }
}

/** Encodes, draws and scan-checks a design. */
class Built(val text: String, val matrix: Matrix, val pixels: Pixels, val scan: Scan, val warnings: List<StyleWarning>)

fun build(payload: Payload, style: Style, size: Int, logo: Pixels?): Built {
    val text = payload.encode()
    var m = matrix(text, logo != null)
    var px = raster(m, style, size, logo)
    var scan = check(px, text)
    if (scan != Scan.OK && logo != null) {
        // A logo hides the middle; some mask patterns leave the reader less to work
        // with than others. Try the other masks and keep the first one that scans.
        for (mask in 0 until 8) {
            val m2 = matrix(text, true, mask)
            val px2 = raster(m2, style, size, logo)
            val s2 = check(px2, text)
            if (s2 == Scan.OK) { m = m2; px = px2; scan = s2; break }
        }
    }
    return Built(text, m, px, scan, style.warnings())
}

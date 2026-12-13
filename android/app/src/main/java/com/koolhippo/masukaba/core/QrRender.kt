// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.core

import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.EncodeHintType
import com.google.zxing.RGBLuminanceSource
import com.google.zxing.common.GlobalHistogramBinarizer
import com.google.zxing.common.HybridBinarizer
import com.google.zxing.qrcode.QRCodeReader
import com.google.zxing.qrcode.QRCodeWriter
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import kotlinx.serialization.Serializable
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.max
import kotlin.math.min
import kotlin.math.pow
import kotlin.math.roundToInt

enum class Dots { SQUARE, ROUNDED, CIRCLE }

/** Colors are 0xRRGGBB. [bg] null = transparent. Same meaning as the desktop app. */
@Serializable
data class Style(
    val fg: Int = 0x1b163a,
    val bg: Int? = 0xffffff,
    val dots: Dots = Dots.SQUARE,
    val roundCorners: Boolean = false,
    val quietZone: Int = 4,
)

enum class StyleWarning { INVERTED, LOW_CONTRAST, THIN_MARGIN }

private fun lum(c: Int): Double {
    fun f(v: Int): Double {
        val s = v / 255.0
        return if (s <= 0.03928) s / 12.92 else ((s + 0.055) / 1.055).pow(2.4)
    }
    return 0.2126 * f(c shr 16 and 0xff) + 0.7152 * f(c shr 8 and 0xff) + 0.0722 * f(c and 0xff)
}

fun contrast(a: Int, b: Int): Double {
    val x = lum(a)
    val y = lum(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)
}

fun Style.warnings(): List<StyleWarning> = buildList {
    val b = bg ?: 0xffffff
    if (lum(fg) > lum(b)) add(StyleWarning.INVERTED)
    if (contrast(fg, b) < 4.0) add(StyleWarning.LOW_CONTRAST)
    if (quietZone < 2) add(StyleWarning.THIN_MARGIN)
}

/** A finished QR matrix. */
class Matrix(val width: Int, private val dark: BooleanArray) {
    operator fun get(x: Int, y: Int) = dark[y * width + x]
    fun inFinder(x: Int, y: Int) = (x < 7 && y < 7) || (x >= width - 7 && y < 7) || (x < 7 && y >= width - 7)
}

/** ARGB pixels, row-major. */
class Pixels(val width: Int, val height: Int, val argb: IntArray = IntArray(width * height))

/**
 * Builds the matrix. Level H (30% repair) with a logo, M (15%) without. Non-ASCII text is
 * marked as UTF-8 (ECI) so phones don't garble Japanese, accents or emoji.
 */
fun matrix(text: String, withLogo: Boolean, mask: Int? = null): Matrix {
    val hints = mutableMapOf<EncodeHintType, Any>(
        EncodeHintType.ERROR_CORRECTION to if (withLogo) ErrorCorrectionLevel.H else ErrorCorrectionLevel.M,
        EncodeHintType.MARGIN to 0,
    )
    if (text.any { it.code > 127 }) hints[EncodeHintType.CHARACTER_SET] = "UTF-8"
    if (mask != null) hints[EncodeHintType.QR_MASK_PATTERN] = mask
    val bm = try {
        QRCodeWriter().encode(text, BarcodeFormat.QR_CODE, 0, 0, hints)
    } catch (e: Exception) {
        throw PayloadException(PayloadError.TOO_LONG)
    }
    val w = bm.width
    val dark = BooleanArray(w * w) { bm.get(it % w, it / w) }
    return Matrix(w, dark)
}

const val LOGO_SIDE = 0.22f

/** Anti-aliased fill (4x4 subsamples) of a rounded square; [round] = radius / side. */
private fun fillInto(buf: FloatArray, size: Int, x0: Float, y0: Float, s: Float, round: Float) {
    val r = s * round
    val ix0 = max(0, floor(x0).toInt())
    val iy0 = max(0, floor(y0).toInt())
    val ix1 = min(size, ceil(x0 + s).toInt())
    val iy1 = min(size, ceil(y0 + s).toInt())
    for (py in iy0 until iy1) for (px in ix0 until ix1) {
        var hit = 0
        for (sy in 0 until 4) for (sx in 0 until 4) {
            val fx = px + (sx + 0.5f) / 4f - x0
            val fy = py + (sy + 0.5f) / 4f - y0
            if (fx < 0 || fy < 0 || fx > s || fy > s) continue
            if (r > 0) {
                val cx = fx.coerceIn(r, s - r)
                val cy = fy.coerceIn(r, s - r)
                if ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy) > r * r) continue
            }
            hit++
        }
        val i = py * size + px
        buf[i] = min(1f, buf[i] + hit / 16f)
    }
}

/** Draws the code [size] x [size] px. [logo] should already be roughly square. */
fun raster(m: Matrix, style: Style, size: Int, logo: Pixels? = null): Pixels {
    val total = m.width + 2 * style.quietZone
    val px = size.toFloat() / total
    val off = style.quietZone * px
    val cover = FloatArray(size * size)
    for (y in 0 until m.width) for (x in 0 until m.width) {
        if (m.inFinder(x, y) || !m[x, y]) continue
        val x0 = off + x * px
        val y0 = off + y * px
        when (style.dots) {
            Dots.CIRCLE -> { val i = px * 0.06f; fillInto(cover, size, x0 + i, y0 + i, px - 2 * i, 0.5f) }
            Dots.ROUNDED -> fillInto(cover, size, x0, y0, px, 0.32f)
            Dots.SQUARE -> fillInto(cover, size, x0 - 0.01f, y0 - 0.01f, px + 0.02f, 0f)
        }
    }
    val rk = if (style.roundCorners) 0.15f else 0f
    for ((fx, fy) in listOf(0 to 0, m.width - 7 to 0, 0 to m.width - 7)) {
        val x0 = off + fx * px
        val y0 = off + fy * px
        val outer = FloatArray(size * size)
        val hole = FloatArray(size * size)
        fillInto(outer, size, x0, y0, 7 * px, rk)
        fillInto(hole, size, x0 + px, y0 + px, 5 * px, rk)
        for (i in cover.indices) cover[i] = min(1f, cover[i] + max(0f, outer[i] - hole[i]))
        fillInto(cover, size, x0 + 2 * px, y0 + 2 * px, 3 * px, rk)
    }
    val out = Pixels(size, size)
    val bgArgb = style.bg?.let { 0xff000000.toInt() or it } ?: 0
    val fr = style.fg shr 16 and 0xff
    val fgc = style.fg shr 8 and 0xff
    val fb = style.fg and 0xff
    for (i in cover.indices) {
        val a = cover[i]
        out.argb[i] = if (a <= 0f) bgArgb else blend(bgArgb, fr, fgc, fb, a)
    }
    if (logo != null) stampLogo(out, logo, style)
    return out
}

private fun blend(under: Int, r: Int, g: Int, b: Int, a: Float): Int {
    val ua = (under ushr 24) / 255f
    val oa = a
    val outA = oa + ua * (1 - oa)
    if (outA <= 0f) return 0
    fun mix(o: Int, u: Int) = ((o * oa + u * ua * (1 - oa)) / outA).roundToInt().coerceIn(0, 255)
    return ((outA * 255).roundToInt() shl 24) or (mix(r, under shr 16 and 0xff) shl 16) or
        (mix(g, under shr 8 and 0xff) shl 8) or mix(b, under and 0xff)
}

private fun stampLogo(img: Pixels, logo: Pixels, style: Style) {
    val size = img.width
    val side = (size * LOGO_SIDE * max(0.6f, 1f - 2f * style.quietZone / 50f)).roundToInt()
    val plate = side + (side * 0.16f).toInt()
    val bg = 0xff000000.toInt() or (style.bg ?: 0xffffff)
    val p0 = (size - plate) / 2
    val rad = plate * 0.22f
    for (y in 0 until plate) for (x in 0 until plate) {
        val fx = x + 0.5f
        val fy = y + 0.5f
        val cx = fx.coerceIn(rad, plate - rad)
        val cy = fy.coerceIn(rad, plate - rad)
        if ((fx - cx) * (fx - cx) + (fy - cy) * (fy - cy) <= rad * rad) img.argb[(p0 + y) * size + p0 + x] = bg
    }
    if (logo.width == 0 || logo.height == 0) return
    val scale = side.toFloat() / max(logo.width, logo.height)
    val nw = max(1, (logo.width * scale).roundToInt())
    val nh = max(1, (logo.height * scale).roundToInt())
    val small = scaleBilinear(logo, nw, nh)
    val ox = (size - nw) / 2
    val oy = (size - nh) / 2
    for (y in 0 until nh) for (x in 0 until nw) {
        val s = small.argb[y * nw + x]
        val a = (s ushr 24) / 255f
        if (a <= 0f) continue
        val i = (oy + y) * size + ox + x
        img.argb[i] = blend(img.argb[i], s shr 16 and 0xff, s shr 8 and 0xff, s and 0xff, a)
    }
}

fun scaleBilinear(src: Pixels, w: Int, h: Int): Pixels {
    val out = Pixels(w, h)
    for (y in 0 until h) for (x in 0 until w) {
        val sx = ((x + 0.5f) * src.width / w - 0.5f).coerceIn(0f, src.width - 1f)
        val sy = ((y + 0.5f) * src.height / h - 0.5f).coerceIn(0f, src.height - 1f)
        val x0 = sx.toInt()
        val y0 = sy.toInt()
        val x1 = min(x0 + 1, src.width - 1)
        val y1 = min(y0 + 1, src.height - 1)
        val dx = sx - x0
        val dy = sy - y0
        var res = 0
        for (sh in intArrayOf(24, 16, 8, 0)) {
            fun c(px: Int, py: Int) = (src.argb[py * src.width + px] ushr sh) and 0xff
            val top = c(x0, y0) * (1 - dx) + c(x1, y0) * dx
            val bot = c(x0, y1) * (1 - dx) + c(x1, y1) * dx
            res = res or ((top * (1 - dy) + bot * dy).roundToInt().coerceIn(0, 255) shl sh)
        }
        out.argb[y * w + x] = res
    }
    return out
}

/** Scan check result: the code read back exactly ([OK]), not at all, or wrongly. */
enum class Scan { OK, UNREADABLE, MISMATCH }

/** Reads the picture with ZXing (the reader inside most Android phones). */
fun decode(img: Pixels): String? {
    // Flatten onto white (transparent PNGs are shown/printed on white).
    val flat = IntArray(img.argb.size) {
        val p = img.argb[it]
        val a = (p ushr 24) / 255f
        fun c(v: Int) = (v * a + 255 * (1 - a)).roundToInt()
        (0xff shl 24) or (c(p shr 16 and 0xff) shl 16) or (c(p shr 8 and 0xff) shl 8) or c(p and 0xff)
    }
    val src = RGBLuminanceSource(img.width, img.height, flat)
    val hints = mapOf(DecodeHintType.TRY_HARDER to true, DecodeHintType.CHARACTER_SET to "UTF-8")
    // Two binarizers: the local one copes with shading, the global one with
    // big flat areas (like a logo plate) that can fool the local one.
    for (bin in listOf(HybridBinarizer(src), GlobalHistogramBinarizer(src))) {
        try {
            return QRCodeReader().decode(BinaryBitmap(bin), hints).text
        } catch (_: Exception) {
        }
    }
    return null
}

fun check(img: Pixels, expected: String): Scan {
    var got = decode(img)
    // Softer, smaller copies are closer to what a camera sees.
    for (f in listOf(0.5f, 0.35f)) {
        if (got != null) break
        got = decode(scaleBilinear(img, max(64, (img.width * f).toInt()), max(64, (img.height * f).toInt())))
    }
    return when (got) {
        null -> Scan.UNREADABLE
        expected -> Scan.OK
        else -> Scan.MISMATCH
    }
}

/** Vector SVG; logo embedded as PNG data URI (pass PNG bytes). */
fun svg(m: Matrix, style: Style, logoPng: ByteArray?): String = buildString {
    val total = m.width + 2 * style.quietZone
    val q = style.quietZone.toFloat()
    fun hex(c: Int) = String.format("#%06x", c and 0xffffff)
    val crisp = style.dots == Dots.SQUARE && !style.roundCorners
    append("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 $total $total\" width=\"${total * 10}\" height=\"${total * 10}\" shape-rendering=\"${if (crisp) "crispEdges" else "geometricPrecision"}\">\n")
    append("<title>QR code made with Masukaba (KoolHippo LLC)</title>\n")
    style.bg?.let { append("<rect width=\"$total\" height=\"$total\" fill=\"${hex(it)}\"/>\n") }
    val fg = hex(style.fg)
    val path = StringBuilder()
    for (y in 0 until m.width) for (x in 0 until m.width) {
        if (!m[x, y] || m.inFinder(x, y)) continue
        val fx = x + q
        val fy = y + q
        when (style.dots) {
            Dots.SQUARE -> path.append("M${n(fx)} ${n(fy)}h1v1h-1z")
            Dots.ROUNDED -> {
                val r = 0.32f
                val b = 1 - 2 * r
                path.append("M${n(fx + r)} ${n(fy)}h${n(b)}a$r $r 0 0 1 $r ${r}v${n(b)}a$r $r 0 0 1 -$r ${r}h-${n(b)}a$r $r 0 0 1 -$r -${r}v-${n(b)}a$r $r 0 0 1 $r -${r}z")
            }
            Dots.CIRCLE -> append("<circle cx=\"${n(fx + 0.5f)}\" cy=\"${n(fy + 0.5f)}\" r=\"0.44\" fill=\"$fg\"/>")
        }
    }
    if (path.isNotEmpty()) append("<path fill=\"$fg\" d=\"$path\"/>\n")
    fun rr(v: Float) = if (style.roundCorners) v * 0.15f else 0f
    for ((fx, fy) in listOf(0 to 0, m.width - 7 to 0, 0 to m.width - 7)) {
        val x = fx + q
        val y = fy + q
        append("<rect x=\"${n(x + 0.5f)}\" y=\"${n(y + 0.5f)}\" width=\"6\" height=\"6\" rx=\"${n(rr(6f))}\" fill=\"none\" stroke=\"$fg\" stroke-width=\"1\"/>")
        append("<rect x=\"${n(x + 2)}\" y=\"${n(y + 2)}\" width=\"3\" height=\"3\" rx=\"${n(rr(3f))}\" fill=\"$fg\"/>\n")
    }
    if (logoPng != null) {
        val side = total * LOGO_SIDE * max(0.6f, 1f - 2f * q / 50f)
        val plate = side * 1.16f
        val c = total / 2f
        append("<rect x=\"${n(c - plate / 2)}\" y=\"${n(c - plate / 2)}\" width=\"${n(plate)}\" height=\"${n(plate)}\" rx=\"${n(plate * 0.22f)}\" fill=\"${hex(style.bg ?: 0xffffff)}\"/>")
        append("<image x=\"${n(c - side / 2)}\" y=\"${n(c - side / 2)}\" width=\"${n(side)}\" height=\"${n(side)}\" preserveAspectRatio=\"xMidYMid meet\" href=\"data:image/png;base64,${java.util.Base64.getEncoder().encodeToString(logoPng)}\"/>\n")
    }
    append("</svg>\n")
}

private fun n(f: Float): String {
    val r = (f * 1000).roundToInt() / 1000f
    return if (r == r.toInt().toFloat()) r.toInt().toString() else r.toString()
}

/**
 * Vector EPS (3 x 3 inches) for print shops and sign makers. Same drawing as the desktop
 * (core/src/render.rs). The logo, if any, is embedded as an RGB image flattened onto the plate.
 */
fun eps(m: Matrix, style: Style, logo: Pixels?): String = buildString {
    val total = m.width + 2f * style.quietZone
    val size = 216f
    val u = size / total
    val q = style.quietZone.toFloat()
    fun f(v: Float) = String.format(java.util.Locale.ROOT, "%.4f", v)
    fun rgb(c: Int) = "${f((c shr 16 and 0xff) / 255f)} ${f((c shr 8 and 0xff) / 255f)} ${f((c and 0xff) / 255f)} setrgbcolor"
    append("%!PS-Adobe-3.0 EPSF-3.0\n")
    append("%%BoundingBox: 0 0 216 216\n%%HiResBoundingBox: 0 0 216.00 216.00\n")
    append("%%Title: QR code made with Masukaba\n%%Creator: Masukaba by KoolHippo LLC\n%%Pages: 1\n%%EndComments\n")
    append("gsave 0 216 translate ${String.format(java.util.Locale.ROOT, "%.6f %.6f", u, -u)} scale\n")
    append("/rr { /r exch def /h exch def /w exch def /y exch def /x exch def\n x r add y moveto x w add y x w add y h add r arct x w add y h add x y h add r arct\n x y h add x y r arct x y x w add y r arct closepath } bind def\n")
    style.bg?.let { append("${rgb(it)} 0 0 ${n(total)} ${n(total)} rectfill\n") }
    append(rgb(style.fg)).append('\n')
    for (y in 0 until m.width) for (x in 0 until m.width) {
        if (!m[x, y] || m.inFinder(x, y)) continue
        val fx = x + q
        val fy = y + q
        when (style.dots) {
            Dots.SQUARE -> append("${n(fx)} ${n(fy)} 1 1 rectfill\n")
            Dots.ROUNDED -> append("newpath ${n(fx)} ${n(fy)} 1 1 0.32 rr fill\n")
            Dots.CIRCLE -> append("newpath ${n(fx + 0.5f)} ${n(fy + 0.5f)} 0.44 0 360 arc fill\n")
        }
    }
    val rk = if (style.roundCorners) 0.15f else 0f
    for ((fx, fy) in listOf(0 to 0, m.width - 7 to 0, 0 to m.width - 7)) {
        val x = fx + q
        val y = fy + q
        if (rk > 0f) {
            append("newpath ${n(x)} ${n(y)} 7 7 ${n(7 * rk)} rr ${n(x + 1)} ${n(y + 1)} 5 5 ${n(5 * rk)} rr eofill\n")
            append("newpath ${n(x + 2)} ${n(y + 2)} 3 3 ${n(3 * rk)} rr fill\n")
        } else {
            append("newpath ${n(x)} ${n(y)} moveto 7 0 rlineto 0 7 rlineto -7 0 rlineto closepath ${n(x + 1)} ${n(y + 1)} moveto 5 0 rlineto 0 5 rlineto -5 0 rlineto closepath eofill\n")
            append("${n(x + 2)} ${n(y + 2)} 3 3 rectfill\n")
        }
    }
    if (logo != null && logo.width > 0 && logo.height > 0) {
        val side = total * LOGO_SIDE * max(0.6f, 1f - 2f * q / 50f)
        val plate = side * 1.16f
        val c = total / 2f
        val bg = style.bg ?: 0xffffff
        append("${rgb(bg)} newpath ${n(c - plate / 2)} ${n(c - plate / 2)} ${n(plate)} ${n(plate)} ${n(plate * 0.22f)} rr fill\n")
        val s = 256f / max(logo.width, logo.height)
        val small = if (s < 1f) scaleBilinear(logo, max(1, (logo.width * s).roundToInt()), max(1, (logo.height * s).roundToInt())) else logo
        val nw = small.width
        val nh = small.height
        val fit = side / max(nw, nh)
        val dw = nw * fit
        val dh = nh * fit
        append("gsave ${n(c - dw / 2)} ${n(c - dh / 2)} translate ${n(dw)} ${n(dh)} scale\n/pic ${nw * 3} string def\n")
        append("$nw $nh 8 [$nw 0 0 $nh 0 0] { currentfile pic readhexstring pop } false 3 colorimage\n")
        val bgc = intArrayOf(bg shr 16 and 0xff, bg shr 8 and 0xff, bg and 0xff)
        var count = 0
        for (p in small.argb) {
            val a = p ushr 24
            for ((k, sh) in intArrayOf(16, 8, 0).withIndex()) {
                val v = ((p shr sh and 0xff) * a + bgc[k] * (255 - a)) / 255
                append(String.format(java.util.Locale.ROOT, "%02x", v))
            }
            if (++count % 24 == 0) append('\n')
        }
        append("\ngrestore\n")
    }
    append("grestore\nshowpage\n%%EOF\n")
}

/**
 * Finds a QR code in any picture (photo, screenshot): tries the picture shrunk to a
 * workable size, smaller copies, and a light-on-dark (inverted) reading.
 */
fun findCode(img0: Pixels): String? {
    val big = max(img0.width, img0.height)
    val img = if (big > 2000) scaleBilinear(img0, max(1, img0.width * 2000 / big), max(1, img0.height * 2000 / big)) else img0
    decode(img)?.let { return it }
    for (f in listOf(0.5f, 0.33f)) {
        val w = (img.width * f).toInt()
        val h = (img.height * f).toInt()
        if (w < 64 || h < 64) break
        decode(scaleBilinear(img, w, h))?.let { return it }
    }
    val inv = Pixels(img.width, img.height, IntArray(img.argb.size) { img.argb[it] xor 0x00ffffff or (0xff shl 24) })
    return decode(inv)
}

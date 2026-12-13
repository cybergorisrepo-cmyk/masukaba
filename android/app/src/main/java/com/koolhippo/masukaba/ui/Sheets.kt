// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import android.text.TextUtils

enum class Template(val perPage: Int) { SIGN(1), TABLE_TENT(1), FLYER(2), MINI_SIGN(4), CARDS(10), STICKERS(20) }
enum class Paper(val wIn: Float, val hIn: Float) { LETTER(8.5f, 11f), A4(210f / 25.4f, 297f / 25.4f) }

data class Sheet(
    val template: Template = Template.SIGN,
    val paper: Paper = Paper.LETTER,
    val headline: String = "",
    val details: List<String> = emptyList(),
    val footer: String = "",
    val accent: Int = 0xd9821a,
    val guides: Boolean = true,
)

/** One code on a page. A null headline/details means "use the sheet's". */
class Item(val code: Bitmap, val headline: String? = null, val details: List<String>? = null)

/** Code size in pixels that looks crisp in each template at [dpi]. */
fun codePx(t: Template, paper: Paper, dpi: Int): Int = when (t) {
    Template.SIGN -> (paper.wIn * dpi * 0.7f).toInt()
    Template.TABLE_TENT -> (paper.wIn * dpi * 0.45f).toInt()
    Template.FLYER -> (paper.hIn * dpi * 0.4f).toInt()
    Template.MINI_SIGN -> (paper.wIn * dpi * 0.4f).toInt()
    Template.CARDS -> (1.7f * dpi).toInt()
    Template.STICKERS -> (1.5f * dpi).toInt()
}

/** A page full of the same code (same layouts as the desktop app). */
fun drawSheet(sheet: Sheet, code: Bitmap, dpi: Int = 200): Bitmap =
    drawPage(sheet, List(sheet.template.perPage) { Item(code) }, dpi)

/**
 * Batch printing straight into a PDF: one slot per code, as many pages as needed.
 * Pages are drawn as vectors (text) with crisp code pictures, one page at a time,
 * so hundreds of codes never sit in memory together. [itemAt] builds each slot's item.
 */
fun writeBatchPdf(sheet: Sheet, count: Int, itemAt: (Int) -> Item, out: java.io.OutputStream, onProgress: (Int) -> Unit = {}) {
    val dpi = 200
    val doc = android.graphics.pdf.PdfDocument()
    try {
        val pw = (sheet.paper.wIn * 72).toInt()
        val ph = (sheet.paper.hIn * 72).toInt()
        var done = 0
        for ((n, chunk) in (0 until count).chunked(sheet.template.perPage).withIndex()) {
            val items = chunk.map { itemAt(it) }
            val pg = doc.startPage(android.graphics.pdf.PdfDocument.PageInfo.Builder(pw, ph, n + 1).create())
            pg.canvas.scale(72f / dpi, 72f / dpi)
            drawPageOn(pg.canvas, sheet, items, dpi)
            doc.finishPage(pg)
            done += items.size
            onProgress(done)
        }
        doc.writeTo(out)
    } finally {
        doc.close()
    }
}

private fun slots(t: Template, w: Int, h: Int, dpi: Int): List<RectF> {
    fun grid(cw: Float, ch: Float, cols: Int, rows: Int): List<RectF> {
        val x0 = (w - cols * cw) / 2
        val y0 = (h - rows * ch) / 2
        return (0 until rows).flatMap { r -> (0 until cols).map { c -> RectF(x0 + c * cw, y0 + r * ch, x0 + (c + 1) * cw, y0 + (r + 1) * ch) } }
    }
    return when (t) {
        Template.SIGN, Template.TABLE_TENT -> listOf(RectF(0f, 0f, w.toFloat(), h.toFloat()))
        Template.FLYER -> listOf(RectF(0f, 0f, w.toFloat(), h / 2f), RectF(0f, h / 2f, w.toFloat(), h.toFloat()))
        Template.MINI_SIGN -> grid(w / 2f, h / 2f, 2, 2)
        Template.CARDS -> grid(3.5f * dpi, 2f * dpi, 2, 5)
        Template.STICKERS -> grid(1.75f * dpi, 1.75f * dpi, 4, 5)
    }
}

private fun drawPage(sheet: Sheet, items: List<Item>, dpi: Int): Bitmap {
    val page = Bitmap.createBitmap((sheet.paper.wIn * dpi).toInt(), (sheet.paper.hIn * dpi).toInt(), Bitmap.Config.ARGB_8888)
    drawPageOn(Canvas(page), sheet, items, dpi)
    return page
}

private fun drawPageOn(c: Canvas, sheet: Sheet, items: List<Item>, dpi: Int) {
    val w = (sheet.paper.wIn * dpi).toInt()
    val h = (sheet.paper.hIn * dpi).toInt()
    c.drawRect(0f, 0f, w.toFloat(), h.toFloat(), Paint().apply { color = Color.WHITE })
    val ink = 0xff2b2160.toInt()
    val accent = 0xff000000.toInt() or sheet.accent
    val k = dpi / 300f // sizes below are written for 300 dpi
    for ((i, r) in slots(sheet.template, w, h, dpi).withIndex()) {
        val item = items.getOrNull(i) ?: break
        val head = item.headline ?: sheet.headline
        val details = item.details ?: sheet.details
        when (sheet.template) {
            Template.SIGN -> vertical(c, r, head, details, sheet.footer, item.code, 1f, dpi, k, ink, accent)
            Template.MINI_SIGN -> {
                vertical(c, r, head, details, sheet.footer, item.code, 0.5f, dpi, k, ink, accent)
                if (sheet.guides) outline(c, r.left, r.top, r.width(), r.height(), k)
            }
            Template.TABLE_TENT -> tableTent(c, w, h, sheet, head, details, item.code, dpi, k, ink, accent)
            Template.FLYER -> {
                horizontal(c, r, head, details, sheet.footer, item.code, Triple(150f, 84f, 44f), 0.3f, 4, dpi, k, ink, accent)
                if (sheet.guides && i == 0) dashed(c, r.bottom, w, k)
            }
            Template.CARDS -> {
                horizontal(c, r, head, details, sheet.footer, item.code, Triple(44f, 30f, 26f), 0.16f, 3, dpi, k, ink, accent)
                if (sheet.guides) outline(c, r.left, r.top, r.width(), r.height(), k)
            }
            Template.STICKERS -> {
                val cell = r.width()
                val label = head.isNotBlank()
                val side = cell * if (label) 0.74f else 0.86f
                codeAt(c, item.code, r.left + (cell - side) / 2, r.top + cell * 0.06f, side)
                if (label) text(c, head, 30 * k, true, r.centerX(), r.top + side + 26 * k, cell - 30 * k, accent, 1)
                if (sheet.guides) outline(c, r.left, r.top, cell, cell, k)
            }
        }
    }
}

private fun codeAt(c: Canvas, code: Bitmap, x: Float, y: Float, side: Float) {
    val p = Paint().apply { isFilterBitmap = side < code.width }
    c.drawBitmap(code, Rect(0, 0, code.width, code.height), RectF(x, y, x + side, y + side), p)
}

/** Headline on top, big code, details under it, footer at the bottom. [s] = 1 for a full page. */
private fun vertical(
    c: Canvas, r: RectF, head: String, details: List<String>, footer: String, code: Bitmap,
    s: Float, dpi: Int, k: Float, ink: Int, accent: Int,
) {
    // Small signs get relatively bigger text and code so they read from a distance.
    val fk = if (s < 1f) s * 1.45f else s
    val ck = if (s < 1f) 0.86f else 0.78f
    val rk = if (s < 1f) 2.2f * s else 4f
    val m = 0.75f * dpi * s
    val tw = r.width() - 2 * m
    var y = r.top + m + 0.4f * dpi * s
    y = text(c, head, 170 * k * fk, true, r.centerX(), y, tw, accent, 3)
    val reserve = rk * dpi * (0.6f + 0.2f * minOf(details.size.coerceAtLeast(1), 3))
    val side = maxOf(minOf(tw * ck, r.bottom - y - reserve), 1f * dpi * s)
    y += 0.3f * dpi * s
    codeAt(c, code, r.centerX() - side / 2, y, side)
    y += side + 0.3f * dpi * s
    for (d in details) y = text(c, d, 84 * k * fk, false, r.centerX(), y, tw, ink, 2)
    if (footer.isNotBlank()) text(c, footer, 44 * k * maxOf(fk, 0.7f), false, r.centerX(), maxOf(r.bottom - m - 60 * k * s, y), tw, ink, 1)
}

/** Code on the left, text on the right (cards and flyers). */
private fun horizontal(
    c: Canvas, r: RectF, head: String, details: List<String>, footer: String, code: Bitmap,
    sizes: Triple<Float, Float, Float>, padIn: Float, headLines: Int, dpi: Int, k: Float, ink: Int, accent: Int,
) {
    val (hs, ds, fs) = sizes
    val pad = padIn * dpi
    val side = minOf(r.height() - 2 * pad, r.width() / 2)
    codeAt(c, code, r.left + pad, r.top + (r.height() - side) / 2, side)
    val tx = r.left + pad + side + pad
    val tw = r.right - tx - pad
    var ty = r.top + pad + hs * k * 0.25f
    ty = text(c, head, hs * k, true, tx, ty, tw, accent, headLines, left = true)
    for (d in details) ty = text(c, d, ds * k, false, tx, ty + ds * k * 0.2f, tw, ink, 2, left = true)
    if (footer.isNotBlank()) text(c, footer, fs * k, false, tx, maxOf(r.bottom - pad - fs * k * 1.3f, ty), tw, ink, 1, left = true)
}

private fun tableTent(
    c: Canvas, w: Int, h: Int, sheet: Sheet, head: String, details: List<String>, code: Bitmap, dpi: Int, k: Float, ink: Int, accent: Int,
) {
    val halfH = h / 2
    val half = Bitmap.createBitmap(w, halfH, Bitmap.Config.ARGB_8888)
    val hc = Canvas(half)
    hc.drawColor(Color.WHITE)
    val m = 0.6f * dpi
    var y = m
    y = text(hc, head, 124 * k, true, w / 2f, y, w - 2 * m, accent, 2)
    val reserve = 0.45f * dpi * details.size + 0.9f * dpi
    val side = maxOf(halfH - y - reserve, 1.5f * dpi)
    y += 0.2f * dpi
    codeAt(hc, code, (w - side) / 2, y, side)
    y += side + 0.2f * dpi
    for (d in details) y = text(hc, d, 64 * k, false, w / 2f, y, w - 2 * m, ink, 1)
    if (sheet.footer.isNotBlank()) text(hc, sheet.footer, 38 * k, false, w / 2f, halfH - m / 2 - 50 * k, w - 2 * m, ink, 1)
    // Top half upside-down so both sides read correctly once folded.
    c.save()
    c.rotate(180f, w / 2f, halfH / 2f)
    c.drawBitmap(half, 0f, 0f, null)
    c.restore()
    c.drawBitmap(half, 0f, halfH.toFloat(), null)
    if (sheet.guides) dashed(c, halfH.toFloat(), w, k)
}

private fun dashed(c: Canvas, y: Float, w: Int, k: Float) {
    val g = Paint().apply { color = 0xffbebec8.toInt(); strokeWidth = 3 * k; pathEffect = DashPathEffect(floatArrayOf(24 * k, 24 * k), 0f) }
    c.drawLine(0f, y, w.toFloat(), y, g)
}

private fun outline(c: Canvas, x: Float, y: Float, w: Float, h: Float, k: Float) {
    c.drawRect(x, y, x + w, y + h, Paint().apply { style = Paint.Style.STROKE; color = 0xffd7d7de.toInt(); strokeWidth = 2 * k })
}

/** Wrapped text that shrinks to fit [maxLines]; returns the y below it. */
private fun text(
    c: Canvas, s: String, px: Float, bold: Boolean, x: Float, y: Float, maxW: Float, color: Int, maxLines: Int, left: Boolean = false,
): Float {
    if (s.isBlank()) return y
    val p = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        this.color = color
        typeface = Typeface.create(Typeface.SANS_SERIF, if (bold) Typeface.BOLD else Typeface.NORMAL)
    }
    var size = px
    var layout: StaticLayout
    while (true) {
        p.textSize = size
        layout = StaticLayout.Builder.obtain(s, 0, s.length, p, maxW.toInt().coerceAtLeast(1))
            .setAlignment(if (left) Layout.Alignment.ALIGN_NORMAL else Layout.Alignment.ALIGN_CENTER)
            .setMaxLines(maxLines).setEllipsize(TextUtils.TruncateAt.END).build()
        val tooMany = (0 until layout.lineCount).any { layout.getEllipsisCount(it) > 0 }
        if (!tooMany || size < px * 0.5f) break
        size *= 0.9f
    }
    c.save()
    c.translate(if (left) x else x - maxW / 2, y)
    layout.draw(c)
    c.restore()
    return y + layout.height + size * 0.15f
}

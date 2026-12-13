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

enum class Template { SIGN, TABLE_TENT, CARDS, STICKERS }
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

/**
 * Draws a printable page (same layouts as the desktop app) at [dpi]. The code bitmap
 * is drawn without smoothing so modules stay crisp.
 */
fun drawSheet(sheet: Sheet, code: Bitmap, dpi: Int = 200): Bitmap {
    val w = (sheet.paper.wIn * dpi).toInt()
    val h = (sheet.paper.hIn * dpi).toInt()
    val page = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
    val c = Canvas(page)
    c.drawColor(Color.WHITE)
    val ink = 0xff2b2160.toInt()
    val accent = 0xff000000.toInt() or sheet.accent
    val k = dpi / 300f // sizes below are written for 300 dpi
    fun codeAt(x: Float, y: Float, side: Float) {
        val p = Paint().apply { isFilterBitmap = side < code.width }
        c.drawBitmap(code, Rect(0, 0, code.width, code.height), RectF(x, y, x + side, y + side), p)
    }
    when (sheet.template) {
        Template.SIGN -> {
            val m = 0.75f * dpi
            var y = m + 0.4f * dpi
            y = text(c, sheet.headline, 170 * k, true, w / 2f, y, w - 2 * m, accent, 3)
            val side = minOf((w - 2 * m) * 0.78f, h - y - 4f * dpi)
            y += 0.35f * dpi
            codeAt((w - side) / 2, y, side)
            y += side + 0.35f * dpi
            for (d in sheet.details) y = text(c, d, 84 * k, false, w / 2f, y, w - 2 * m, ink, 2)
            if (sheet.footer.isNotBlank()) text(c, sheet.footer, 44 * k, false, w / 2f, h - m - 60 * k, w - 2 * m, ink, 1)
        }
        Template.TABLE_TENT -> {
            val halfH = h / 2
            val half = Bitmap.createBitmap(w, halfH, Bitmap.Config.ARGB_8888)
            val hc = Canvas(half)
            hc.drawColor(Color.WHITE)
            val m = 0.6f * dpi
            var y = m
            y = text(hc, sheet.headline, 124 * k, true, w / 2f, y, w - 2 * m, accent, 2)
            val reserve = 0.45f * dpi * sheet.details.size + 0.9f * dpi
            val side = maxOf(halfH - y - reserve, 1.5f * dpi)
            y += 0.2f * dpi
            val p = Paint().apply { isFilterBitmap = side < code.width }
            hc.drawBitmap(code, Rect(0, 0, code.width, code.height), RectF((w - side) / 2, y, (w + side) / 2, y + side), p)
            y += side + 0.2f * dpi
            for (d in sheet.details) y = text(hc, d, 64 * k, false, w / 2f, y, w - 2 * m, ink, 1)
            if (sheet.footer.isNotBlank()) text(hc, sheet.footer, 38 * k, false, w / 2f, halfH - m / 2 - 50 * k, w - 2 * m, ink, 1)
            // Top half upside-down so both sides read correctly once folded.
            c.save()
            c.rotate(180f, w / 2f, halfH / 2f)
            c.drawBitmap(half, 0f, 0f, null)
            c.restore()
            c.drawBitmap(half, 0f, halfH.toFloat(), null)
            if (sheet.guides) {
                val g = Paint().apply { color = 0xffbebec8.toInt(); strokeWidth = 3 * k; pathEffect = DashPathEffect(floatArrayOf(24 * k, 24 * k), 0f) }
                c.drawLine(0f, halfH.toFloat(), w.toFloat(), halfH.toFloat(), g)
            }
        }
        Template.CARDS -> {
            val cw = 3.5f * dpi
            val ch = 2f * dpi
            val x0 = (w - 2 * cw) / 2
            val y0 = (h - 5 * ch) / 2
            for (r in 0 until 5) for (col in 0 until 2) {
                val cx = x0 + col * cw
                val cy = y0 + r * ch
                val pad = 0.16f * dpi
                val side = ch - 2 * pad
                codeAt(cx + pad, cy + pad, side)
                val tx = cx + pad + side + pad / 2
                val tw = cw - (tx - cx) - pad
                var ty = cy + pad + 10 * k
                ty = text(c, sheet.headline, 44 * k, true, tx, ty, tw, accent, 3, left = true)
                for (d in sheet.details) ty = text(c, d, 30 * k, false, tx, ty + 6 * k, tw, ink, 2, left = true)
                if (sheet.footer.isNotBlank()) text(c, sheet.footer, 26 * k, false, tx, cy + ch - pad - 34 * k, tw, ink, 1, left = true)
                if (sheet.guides) outline(c, cx, cy, cw, ch, k)
            }
        }
        Template.STICKERS -> {
            val cell = 1.75f * dpi
            val x0 = (w - 4 * cell) / 2
            val y0 = (h - 5 * cell) / 2
            for (r in 0 until 5) for (col in 0 until 4) {
                val cx = x0 + col * cell
                val cy = y0 + r * cell
                val label = sheet.headline.isNotBlank()
                val side = cell * if (label) 0.74f else 0.86f
                codeAt(cx + (cell - side) / 2, cy + cell * 0.06f, side)
                if (label) text(c, sheet.headline, 30 * k, true, cx + cell / 2, cy + side + 26 * k, cell - 30 * k, accent, 1)
                if (sheet.guides) outline(c, cx, cy, cell, cell, k)
            }
        }
    }
    return page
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

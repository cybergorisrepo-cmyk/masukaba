// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import android.content.ClipData
import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.Button
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.runtime.rememberCoroutineScope
import com.koolhippo.masukaba.R
import com.koolhippo.masukaba.core.Inspected
import com.koolhippo.masukaba.core.Payload
import com.koolhippo.masukaba.core.Risk
import com.koolhippo.masukaba.core.findCode
import com.koolhippo.masukaba.core.inspect
import kotlinx.coroutines.launch

/** What the Scan tab shows: nothing yet, "no code found", or what's inside. */
class ScanResult(val picture: ImageBitmap?, val found: Inspected?)

/** Reads a picked or shared picture and looks for a QR code in it. Runs off the main thread. */
fun scanUri(ctx: Context, uri: Uri): Pair<Bitmap?, Inspected?> {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    ctx.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
    var sample = 1
    while (maxOf(bounds.outWidth, bounds.outHeight) / sample > 2400) sample *= 2
    val bmp = ctx.contentResolver.openInputStream(uri)?.use {
        BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inSampleSize = sample; inPreferredConfig = Bitmap.Config.ARGB_8888 })
    } ?: return null to null
    val soft = if (bmp.config == Bitmap.Config.ARGB_8888) bmp else bmp.copy(Bitmap.Config.ARGB_8888, false)
    val text = findCode(soft.toPixels())
    return soft to text?.let { inspect(it) }
}

@Composable
fun riskText(r: Risk): String = when (r) {
    Risk.NotHttps -> stringResource(R.string.r_https)
    Risk.IpAddress -> stringResource(R.string.r_ip)
    Risk.LookAlikeLetters -> stringResource(R.string.r_lookalike)
    Risk.ShortLink -> stringResource(R.string.r_short)
    Risk.DynamicQrService -> stringResource(R.string.r_dynamic) + "\n" + stringResource(R.string.r_dynamic_tip)
    Risk.HiddenUser -> stringResource(R.string.r_user)
    is Risk.BrandLookAlike -> stringResource(R.string.r_brand, r.brand)
    Risk.FileDownload -> stringResource(R.string.r_file)
    Risk.OddScheme -> stringResource(R.string.r_scheme)
}

/** The "Heads up" box shown under a preview or a scan result. */
@Composable
fun RiskBox(risks: List<Risk>) {
    if (risks.isEmpty()) return
    Column(
        Modifier.fillMaxWidth().clip(RoundedCornerShape(12.dp)).background(Warn.copy(alpha = 0.12f)).padding(12.dp),
        verticalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Rounded.Warning, null, tint = Warn)
            Spacer(Modifier.width(6.dp))
            Text(stringResource(R.string.heads_up), color = Warn, fontWeight = FontWeight.Bold)
        }
        for (r in risks) Text("• " + riskText(r), color = Ink, fontSize = 14.sp)
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ScanScreen(result: ScanResult?, busy: Boolean, onPick: () -> Unit, onMakeCopy: (Payload) -> Unit) {
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val ctx = LocalContext.current
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Section {
            Text(stringResource(R.string.scan_intro), color = Ink)
            Button(onClick = onPick, enabled = !busy) { Text(stringResource(if (busy) R.string.working else R.string.pick_picture)) }
        }
        if (result != null) Section {
            result.picture?.let {
                Box(Modifier.fillMaxWidth().heightIn(max = 260.dp).clip(RoundedCornerShape(12.dp)).background(PreviewBg), contentAlignment = Alignment.Center) {
                    Image(it, null, Modifier.fillMaxWidth().heightIn(max = 260.dp), contentScale = ContentScale.Fit)
                }
            }
            val f = result.found
            if (f == null) {
                Text(stringResource(R.string.scan_none), color = Warn, fontWeight = FontWeight.SemiBold)
            } else {
                Text(stringResource(R.string.scan_found), fontWeight = FontWeight.Bold, fontSize = 18.sp, color = Ink)
                Text(kindLabel(f.kind), color = Amber, fontSize = 13.sp)
                SelectionContainer { Text(f.text, color = Ink, fontSize = 15.sp) }
                if (f.risks.isEmpty()) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Icon(Icons.Rounded.CheckCircle, null, tint = OkGreen)
                        Spacer(Modifier.width(6.dp))
                        Text(stringResource(R.string.r_none), color = Ink, fontSize = 14.sp)
                    }
                } else RiskBox(f.risks)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    OutlinedButton(onClick = {
                        scope.launch { clipboard.setClipEntry(ClipEntry(ClipData.newPlainText("QR", f.text))) }
                        android.widget.Toast.makeText(ctx, R.string.copied, android.widget.Toast.LENGTH_SHORT).show()
                    }) { Text(stringResource(R.string.copy_text)) }
                    val p = f.payload
                    // Never offer to copy a code that shows signs of a trick.
                    if (p != null && f.risks.none { it.tricky }) Button(onClick = { onMakeCopy(p) }) { Text(stringResource(R.string.make_copy)) }
                }
            }
        }
    }
}

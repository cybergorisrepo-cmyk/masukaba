// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import android.os.Build
import android.util.Log
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Bookmarks
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.Print
import androidx.compose.material.icons.rounded.QrCode2
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.Warning
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Slider
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.FilterQuality
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.FileProvider
import androidx.print.PrintHelper
import com.koolhippo.masukaba.BuildConfig
import com.koolhippo.masukaba.R
import com.koolhippo.masukaba.core.Built
import com.koolhippo.masukaba.core.Design
import com.koolhippo.masukaba.core.Dots
import com.koolhippo.masukaba.core.Kind
import com.koolhippo.masukaba.core.Library
import com.koolhippo.masukaba.core.Payload
import com.koolhippo.masukaba.core.PayloadError
import com.koolhippo.masukaba.core.PayloadException
import com.koolhippo.masukaba.core.Pixels
import com.koolhippo.masukaba.core.Scan
import com.koolhippo.masukaba.core.Store
import com.koolhippo.masukaba.core.Style
import com.koolhippo.masukaba.core.StyleWarning
import com.koolhippo.masukaba.core.WifiSecurity
import com.koolhippo.masukaba.core.build
import com.koolhippo.masukaba.core.svg
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.io.File

private const val TAG = "Masukaba"
private const val PREVIEW_PX = 720

enum class Tab { MAKE, PRINT, CODES }

fun Pixels.toBitmap(): Bitmap = Bitmap.createBitmap(argb, width, height, Bitmap.Config.ARGB_8888)

fun Bitmap.toPixels(): Pixels {
    val p = Pixels(width, height)
    getPixels(p.argb, 0, width, 0, 0, width, height)
    return p
}

fun Bitmap.pngBytes(): ByteArray = ByteArrayOutputStream().also { compress(Bitmap.CompressFormat.PNG, 100, it) }.toByteArray()

/** Decodes a picked picture, shrinks it to at most 512 px and returns PNG bytes. */
fun normalizeLogo(ctx: Context, uri: Uri): ByteArray? = runCatching {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    ctx.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
    var sample = 1
    while (maxOf(bounds.outWidth, bounds.outHeight) / sample > 1024) sample *= 2
    val bmp = ctx.contentResolver.openInputStream(uri)?.use {
        BitmapFactory.decodeStream(it, null, BitmapFactory.Options().apply { inSampleSize = sample })
    } ?: return null
    val s = 512f / maxOf(bmp.width, bmp.height)
    val scaled = if (s < 1f) Bitmap.createScaledBitmap(bmp, (bmp.width * s).toInt().coerceAtLeast(1), (bmp.height * s).toInt().coerceAtLeast(1), true) else bmp
    scaled.pngBytes()
}.getOrNull()

fun logoPixels(png: ByteArray?): Pixels? = png?.let { b -> BitmapFactory.decodeByteArray(b, 0, b.size)?.toPixels() }

class Preview(val built: Built?, val error: PayloadError?, val image: ImageBitmap?)

@Composable
fun kindLabel(k: Kind) = stringResource(
    when (k) {
        Kind.LINK -> R.string.kind_link
        Kind.REVIEW -> R.string.kind_review
        Kind.WIFI -> R.string.kind_wifi
        Kind.CONTACT -> R.string.kind_contact
        Kind.EMAIL -> R.string.kind_email
        Kind.PHONE -> R.string.kind_phone
        Kind.SMS -> R.string.kind_sms
        Kind.TEXT -> R.string.kind_text
    },
)

fun errorText(e: PayloadError) = when (e) {
    PayloadError.EMPTY -> R.string.fix_first
    PayloadError.BAD_URL -> R.string.e_url
    PayloadError.BAD_EMAIL -> R.string.e_email
    PayloadError.BAD_PHONE -> R.string.e_phone
    PayloadError.WIFI_PASSWORD_TOO_SHORT -> R.string.e_wpa
    PayloadError.WEP_KEY_LENGTH -> R.string.e_wep
    PayloadError.TOO_LONG -> R.string.e_long
}

fun headlineFor(ctx: Context, p: Payload) = ctx.getString(
    when (p.kind) {
        Kind.LINK, Kind.TEXT -> R.string.h_link
        Kind.REVIEW -> R.string.h_review
        Kind.WIFI -> R.string.h_wifi
        Kind.CONTACT -> R.string.h_contact
        Kind.EMAIL -> R.string.h_email
        Kind.PHONE -> R.string.h_phone
        Kind.SMS -> R.string.h_sms
    },
)

fun detailsFor(ctx: Context, p: Payload): String = when (p.kind) {
    Kind.WIFI -> buildString {
        append(ctx.getString(R.string.d_network)).append(": ").append(p.ssid)
        if (p.security != WifiSecurity.OPEN && p.password.isNotEmpty()) append('\n').append(ctx.getString(R.string.f_password)).append(": ").append(p.password)
    }
    Kind.CONTACT -> listOf(p.name, p.org).filter { it.isNotBlank() }.joinToString("\n")
    Kind.TEXT -> ""
    else -> p.summary()
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun MasukabaApp() {
    val ctx = LocalContext.current
    val res = LocalResources.current
    val scope = rememberCoroutineScope()
    val snack = remember { SnackbarHostState() }
    val store = remember { Store(ctx.filesDir) }
    val codes = remember { mutableStateListOf<Design>() }
    var tab by remember { mutableStateOf(Tab.MAKE) }
    var payload by remember { mutableStateOf(Payload()) }
    var style by remember { mutableStateOf(Style()) }
    var logoPng by remember { mutableStateOf<ByteArray?>(null) }
    var editingId by remember { mutableStateOf<Long?>(null) }
    var preview by remember { mutableStateOf(Preview(null, PayloadError.EMPTY, null)) }
    var sheet by remember { mutableStateOf(Sheet(paper = if (java.util.Locale.getDefault().country in setOf("US", "CA", "MX", "PH")) Paper.LETTER else Paper.A4)) }
    var detailsText by remember { mutableStateOf("") }
    var sheetEdited by remember { mutableStateOf(false) }
    var showSettings by remember { mutableStateOf(false) }

    fun say(id: Int) = scope.launch { snack.showSnackbar(res.getString(id)) }
    fun persist() = scope.launch(Dispatchers.IO) {
        runCatching { store.save(Library(codes = codes.toList())) }.onFailure { Log.e(TAG, "save", it); say(R.string.e_save) }
    }

    LaunchedEffect(Unit) {
        val (lib, note) = withContext(Dispatchers.IO) { store.load() }
        note?.let { Log.w(TAG, "library: $it") }
        codes.clear(); codes.addAll(lib.codes)
    }
    // Rebuild the preview shortly after the person stops typing.
    LaunchedEffect(payload, style, logoPng) {
        delay(120)
        preview = withContext(Dispatchers.Default) {
            try {
                val b = build(payload, style, PREVIEW_PX, logoPixels(logoPng))
                if (b.scan == Scan.MISMATCH) Log.e(TAG, "scan mismatch for ${payload.kind}")
                Preview(b, null, b.pixels.toBitmap().asImageBitmap())
            } catch (e: PayloadException) {
                Preview(null, e.error, null)
            }
        }
        if (!sheetEdited) {
            detailsText = detailsFor(ctx, payload)
            sheet = sheet.copy(headline = headlineFor(ctx, payload), details = detailsText.lines().filter { it.isNotBlank() })
        }
    }

    val pickLogo = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
        if (uri != null) {
            val b = normalizeLogo(ctx, uri)
            if (b == null) say(R.string.e_logo) else logoPng = b
        }
    }
    val savePng = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/png")) { uri ->
        uri ?: return@rememberLauncherForActivityResult
        scope.launch {
            val ok = withContext(Dispatchers.IO) {
                runCatching {
                    val b = build(payload, style, 1200, logoPixels(logoPng))
                    ctx.contentResolver.openOutputStream(uri)?.use { it.write(b.pixels.toBitmap().pngBytes()) } != null
                }.getOrDefault(false)
            }
            say(if (ok) R.string.saved else R.string.e_save)
        }
    }
    val saveSvg = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/svg+xml")) { uri ->
        uri ?: return@rememberLauncherForActivityResult
        val b = preview.built ?: return@rememberLauncherForActivityResult
        scope.launch {
            val ok = withContext(Dispatchers.IO) {
                runCatching { ctx.contentResolver.openOutputStream(uri)?.use { it.write(svg(b.matrix, style, logoPng).toByteArray()) } != null }.getOrDefault(false)
            }
            say(if (ok) R.string.saved else R.string.e_save)
        }
    }

    fun fileStem(): String {
        val s = payload.summary().lowercase().map { if (it.isLetterOrDigit()) it else '-' }.joinToString("")
            .split('-').filter { it.isNotEmpty() }.take(5).joinToString("-")
        return if (s.isEmpty()) "qr-code" else "qr-$s"
    }

    fun share() = scope.launch {
        val uri = withContext(Dispatchers.IO) {
            runCatching {
                val dir = File(ctx.cacheDir, "share").apply { mkdirs() }
                val f = File(dir, "${fileStem()}.png")
                f.writeBytes(build(payload, style, 1200, logoPixels(logoPng)).pixels.toBitmap().pngBytes())
                FileProvider.getUriForFile(ctx, "${ctx.packageName}.files", f)
            }.getOrNull()
        } ?: run { say(R.string.e_save); return@launch }
        val send = Intent(Intent.ACTION_SEND).setType("image/png").putExtra(Intent.EXTRA_STREAM, uri).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        ctx.startActivity(Intent.createChooser(send, null))
    }

    fun saveToCodes() {
        val d = Design(id = editingId ?: System.currentTimeMillis(), name = payload.summary(), payload = payload, style = style,
            logoPng = logoPng?.let { java.util.Base64.getEncoder().encodeToString(it) })
        val i = codes.indexOfFirst { it.id == d.id }
        if (i >= 0) codes[i] = d.copy(name = codes[i].name.ifBlank { d.name }) else codes.add(0, d)
        editingId = d.id
        persist()
        say(R.string.saved)
    }

    fun printSheet() = scope.launch {
        val page = withContext(Dispatchers.Default) {
            runCatching {
                val dpi = 200
                val codePx = when (sheet.template) {
                    Template.SIGN -> (sheet.paper.wIn * dpi * 0.7f).toInt()
                    Template.TABLE_TENT -> (sheet.paper.wIn * dpi * 0.45f).toInt()
                    Template.CARDS -> (1.7f * dpi).toInt()
                    Template.STICKERS -> (1.5f * dpi).toInt()
                }
                drawSheet(sheet, build(payload, style, codePx, logoPixels(logoPng)).pixels.toBitmap(), dpi)
            }.getOrNull()
        } ?: run { say(R.string.e_save); return@launch }
        PrintHelper(ctx).apply { scaleMode = PrintHelper.SCALE_MODE_FIT }.printBitmap("Masukaba ${fileStem()}", page)
    }

    Scaffold(
        containerColor = PaperBg,
        snackbarHost = { SnackbarHost(snack) },
        topBar = {
            TopAppBar(
                colors = TopAppBarDefaults.topAppBarColors(containerColor = Color.White),
                title = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Image(painterResource(R.mipmap.ic_launcher), null, Modifier.size(36.dp))
                        Spacer(Modifier.width(10.dp))
                        Column {
                            Text("Masukaba", color = Amber, fontWeight = FontWeight.Bold, fontSize = 21.sp)
                            Text(stringResource(R.string.tagline), color = Ink, fontSize = 12.sp)
                        }
                    }
                },
                actions = {
                    IconButton(onClick = { showSettings = true }) { Icon(Icons.Rounded.Settings, stringResource(R.string.settings), tint = Ink) }
                },
            )
        },
        bottomBar = {
            NavigationBar(containerColor = Color.White) {
                for ((t, icon, label) in listOf(
                    Triple(Tab.MAKE, Icons.Rounded.QrCode2, R.string.tab_make),
                    Triple(Tab.PRINT, Icons.Rounded.Print, R.string.tab_print),
                    Triple(Tab.CODES, Icons.Rounded.Bookmarks, R.string.tab_codes),
                )) {
                    NavigationBarItem(selected = tab == t, onClick = { tab = t }, icon = { Icon(icon, null) }, label = { Text(stringResource(label)) })
                }
            }
        },
    ) { pad ->
        Box(Modifier.padding(pad).fillMaxSize()) {
            when (tab) {
                Tab.MAKE -> MakeScreen(
                    payload, { payload = it; if (it.kind != payload.kind) editingId = null }, style, { style = it }, logoPng != null,
                    onAddLogo = { pickLogo.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) },
                    onRemoveLogo = { logoPng = null }, preview = preview,
                    onSavePng = { savePng.launch("${fileStem()}.png") }, onSaveSvg = { saveSvg.launch("${fileStem()}.svg") },
                    onShare = { share() }, onSaveToCodes = { saveToCodes() }, onPrint = { tab = Tab.PRINT },
                )
                Tab.PRINT -> PrintScreen(
                    ok = preview.built != null, sheet = sheet, detailsText = detailsText,
                    onSheet = { sheet = it; sheetEdited = true },
                    onDetails = { detailsText = it; sheetEdited = true; sheet = sheet.copy(details = it.lines().filter { l -> l.isNotBlank() }) },
                    preview = preview, onPrint = { printSheet() }, onMake = { tab = Tab.MAKE },
                )
                Tab.CODES -> CodesScreen(
                    codes,
                    onOpen = { d ->
                        payload = d.payload; style = d.style; logoPng = d.logoBytes(); editingId = d.id; sheetEdited = false; tab = Tab.MAKE
                    },
                    onDelete = { d -> codes.removeAll { it.id == d.id }; if (editingId == d.id) editingId = null; persist() },
                )
            }
        }
    }
    if (showSettings) SettingsDialog { showSettings = false }
}

@Composable
private fun Section(content: @Composable () -> Unit) {
    Card(
        Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = Color.White),
        shape = RoundedCornerShape(18.dp),
        border = androidx.compose.foundation.BorderStroke(1.dp, Color(0xFFF0E4CC)),
    ) { Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) { content() } }
}

@Composable
private fun Field(label: Int, value: String, onChange: (String) -> Unit, hint: String = "", multi: Boolean = false, type: KeyboardType = KeyboardType.Text) {
    OutlinedTextField(
        value = value, onValueChange = onChange, label = { Text(stringResource(label)) },
        placeholder = if (hint.isEmpty()) null else ({ Text(hint) }),
        singleLine = !multi, minLines = if (multi) 3 else 1, modifier = Modifier.fillMaxWidth(),
        keyboardOptions = KeyboardOptions(keyboardType = type),
    )
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MakeScreen(
    p: Payload, onPayload: (Payload) -> Unit, style: Style, onStyle: (Style) -> Unit, hasLogo: Boolean,
    onAddLogo: () -> Unit, onRemoveLogo: () -> Unit, preview: Preview,
    onSavePng: () -> Unit, onSaveSvg: () -> Unit, onShare: () -> Unit, onSaveToCodes: () -> Unit, onPrint: () -> Unit,
) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Section {
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (k in Kind.entries) FilterChip(selected = p.kind == k, onClick = { if (p.kind != k) onPayload(Payload.empty(k)) }, label = { Text(kindLabel(k)) })
            }
            when (p.kind) {
                Kind.LINK -> Field(R.string.f_url, p.url, { onPayload(p.copy(url = it)) }, "yourshop.com/menu", type = KeyboardType.Uri)
                Kind.REVIEW -> Field(R.string.f_review_url, p.url, { onPayload(p.copy(url = it)) }, "g.page/r/…/review", type = KeyboardType.Uri)
                Kind.WIFI -> {
                    Field(R.string.f_ssid, p.ssid, { onPayload(p.copy(ssid = it)) }, "Cafe Guest")
                    if (p.security != WifiSecurity.OPEN) Field(R.string.f_password, p.password, { onPayload(p.copy(password = it)) }, type = KeyboardType.Password)
                    Text(stringResource(R.string.f_security), fontWeight = FontWeight.SemiBold)
                    FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        for ((s, l) in listOf(WifiSecurity.WPA to "WPA/WPA2/WPA3", WifiSecurity.WEP to "WEP", WifiSecurity.OPEN to stringResource(R.string.f_open))) {
                            FilterChip(selected = p.security == s, onClick = { onPayload(p.copy(security = s)) }, label = { Text(l) })
                        }
                    }
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Switch(p.hidden, { onPayload(p.copy(hidden = it)) }); Spacer(Modifier.width(8.dp)); Text(stringResource(R.string.f_hidden))
                    }
                }
                Kind.CONTACT -> {
                    Field(R.string.f_name, p.name, { onPayload(p.copy(name = it)) })
                    Field(R.string.f_org, p.org, { onPayload(p.copy(org = it)) })
                    Field(R.string.f_title, p.title, { onPayload(p.copy(title = it)) })
                    Field(R.string.f_phone, p.phone, { onPayload(p.copy(phone = it)) }, type = KeyboardType.Phone)
                    Field(R.string.f_email, p.email, { onPayload(p.copy(email = it)) }, type = KeyboardType.Email)
                    Field(R.string.f_website, p.website, { onPayload(p.copy(website = it)) }, type = KeyboardType.Uri)
                    Field(R.string.f_address, p.address, { onPayload(p.copy(address = it)) })
                    Field(R.string.f_note, p.note, { onPayload(p.copy(note = it)) })
                }
                Kind.EMAIL -> {
                    Field(R.string.f_to, p.email, { onPayload(p.copy(email = it)) }, type = KeyboardType.Email)
                    Field(R.string.f_subject, p.subject, { onPayload(p.copy(subject = it)) })
                    Field(R.string.f_body, p.message, { onPayload(p.copy(message = it)) }, multi = true)
                }
                Kind.PHONE -> Field(R.string.f_phone, p.phone, { onPayload(p.copy(phone = it)) }, "+1 205 555 0100", type = KeyboardType.Phone)
                Kind.SMS -> {
                    Field(R.string.f_phone, p.phone, { onPayload(p.copy(phone = it)) }, type = KeyboardType.Phone)
                    Field(R.string.f_body, p.message, { onPayload(p.copy(message = it)) }, multi = true)
                }
                Kind.TEXT -> Field(R.string.f_text, p.text, { onPayload(p.copy(text = it)) }, multi = true)
            }
        }

        // Preview
        Section {
            Box(
                Modifier.fillMaxWidth().aspectRatio(1f).clip(RoundedCornerShape(16.dp)).background(Color(0xFFEEE9DF)).padding(12.dp),
                contentAlignment = Alignment.Center,
            ) {
                val img = preview.image
                if (img != null) {
                    Image(img, null, Modifier.fillMaxSize(), filterQuality = FilterQuality.Medium)
                } else {
                    Text(stringResource(preview.error?.let { errorText(it) } ?: R.string.fix_first), color = Ink, modifier = Modifier.padding(20.dp))
                }
            }
            preview.built?.let { b ->
                val ok = b.scan == Scan.OK
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center) {
                    Icon(if (ok) Icons.Rounded.CheckCircle else Icons.Rounded.Warning, null, tint = if (ok) OkGreen else Warn)
                    Spacer(Modifier.width(6.dp))
                    Text(stringResource(if (ok) R.string.scans_ok else R.string.scan_fail), color = if (ok) OkGreen else Warn, fontWeight = FontWeight.SemiBold)
                }
                for (w in b.warnings) {
                    Text(stringResource(when (w) {
                        StyleWarning.INVERTED -> R.string.warn_inverted
                        StyleWarning.LOW_CONTRAST -> R.string.warn_contrast
                        StyleWarning.THIN_MARGIN -> R.string.warn_margin
                    }), color = Warn, fontSize = 13.sp)
                }
            }
            val enabled = preview.built?.scan == Scan.OK
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Button(onClick = onShare, enabled = enabled) { Text(stringResource(R.string.share)) }
                OutlinedButton(onClick = onSavePng, enabled = enabled) { Text(stringResource(R.string.save_png)) }
                OutlinedButton(onClick = onSaveSvg, enabled = enabled) { Text(stringResource(R.string.save_svg)) }
                OutlinedButton(onClick = onSaveToCodes, enabled = enabled) { Text(stringResource(R.string.save_to_codes)) }
                OutlinedButton(onClick = onPrint, enabled = enabled) { Text(stringResource(R.string.tab_print)) }
            }
        }

        // Style
        Section {
            Text(stringResource(R.string.style), fontWeight = FontWeight.Bold, fontSize = 18.sp)
            Text(stringResource(R.string.code_color))
            Swatches(listOf(0x1b163a, 0x000000, 0x8a3c00, 0x0b4f3a, 0x5a1d8a, 0x0d3b66, 0xb3261e, 0x2b2160), style.fg) { onStyle(style.copy(fg = it)) }
            Text(stringResource(R.string.background))
            Swatches(listOf(0xffffff, 0xfff6e3, 0xf0fbf4, 0xfaf5ff, 0xf2f8ff, 0xfff0f3), style.bg ?: -1) { onStyle(style.copy(bg = it)) }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Switch(style.bg == null, { onStyle(style.copy(bg = if (it) null else 0xffffff)) }); Spacer(Modifier.width(8.dp)); Text(stringResource(R.string.transparent))
            }
            Text(stringResource(R.string.dots))
            SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                val opts = listOf(Dots.SQUARE to R.string.dots_square, Dots.ROUNDED to R.string.dots_rounded, Dots.CIRCLE to R.string.dots_circle)
                opts.forEachIndexed { i, (d, l) ->
                    SegmentedButton(selected = style.dots == d, onClick = { onStyle(style.copy(dots = d)) }, shape = SegmentedButtonDefaults.itemShape(i, opts.size)) { Text(stringResource(l)) }
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Switch(style.roundCorners, { onStyle(style.copy(roundCorners = it)) }); Spacer(Modifier.width(8.dp)); Text(stringResource(R.string.round_corners))
            }
            Text("${stringResource(R.string.margin)}: ${style.quietZone}")
            Slider(value = style.quietZone.toFloat(), onValueChange = { onStyle(style.copy(quietZone = it.toInt())) }, valueRange = 1f..8f, steps = 6)
            Text(stringResource(R.string.logo))
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutlinedButton(onClick = onAddLogo) { Text(stringResource(R.string.add_logo)) }
                if (hasLogo) TextButton(onClick = onRemoveLogo) { Text(stringResource(R.string.remove)) }
            }
        }
        Text(stringResource(R.string.promise), fontSize = 12.sp, color = Ink, modifier = Modifier.padding(horizontal = 6.dp))
        Spacer(Modifier.height(8.dp))
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun Swatches(colors: List<Int>, selected: Int, onPick: (Int) -> Unit) {
    FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        for (c in colors) {
            Box(
                Modifier.size(34.dp).clip(CircleShape).background(Color(0xff000000.toInt() or c))
                    .border(if (c == selected) 3.dp else 1.dp, if (c == selected) Amber else Color(0xFFD0C8B8), CircleShape)
                    .clickable { onPick(c) },
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun PrintScreen(
    ok: Boolean, sheet: Sheet, detailsText: String, onSheet: (Sheet) -> Unit, onDetails: (String) -> Unit,
    preview: Preview, onPrint: () -> Unit, onMake: () -> Unit,
) {
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if (!ok) {
            Section {
                Text(stringResource(R.string.fix_first))
                Button(onClick = onMake) { Text(stringResource(R.string.tab_make)) }
            }
            return@Column
        }
        Section {
            Text(stringResource(R.string.template), fontWeight = FontWeight.SemiBold)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for ((t, l) in listOf(Template.SIGN to R.string.t_sign, Template.TABLE_TENT to R.string.t_tent, Template.CARDS to R.string.t_cards, Template.STICKERS to R.string.t_stickers)) {
                    FilterChip(selected = sheet.template == t, onClick = { onSheet(sheet.copy(template = t)) }, label = { Text(stringResource(l)) })
                }
            }
            Text(stringResource(R.string.paper), fontWeight = FontWeight.SemiBold)
            Row(verticalAlignment = Alignment.CenterVertically) {
                RadioButton(sheet.paper == Paper.LETTER, { onSheet(sheet.copy(paper = Paper.LETTER)) }); Text("US Letter")
                Spacer(Modifier.width(12.dp))
                RadioButton(sheet.paper == Paper.A4, { onSheet(sheet.copy(paper = Paper.A4)) }); Text("A4")
            }
            Field(R.string.headline, sheet.headline, { onSheet(sheet.copy(headline = it)) })
            Field(R.string.details, detailsText, onDetails, multi = true)
            Field(R.string.footer, sheet.footer, { onSheet(sheet.copy(footer = it)) })
            Row(verticalAlignment = Alignment.CenterVertically) {
                Switch(sheet.guides, { onSheet(sheet.copy(guides = it)) }); Spacer(Modifier.width(8.dp)); Text(stringResource(R.string.guides))
            }
        }
        SheetPreview(sheet, preview)
        Button(onClick = onPrint, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.print_now)) }
        Text(stringResource(R.string.print_tip), fontSize = 12.sp)
    }
}

@Composable
private fun SheetPreview(sheet: Sheet, preview: Preview) {
    var img by remember { mutableStateOf<ImageBitmap?>(null) }
    LaunchedEffect(sheet, preview) {
        delay(200)
        val code = preview.built?.pixels ?: return@LaunchedEffect
        img = withContext(Dispatchers.Default) { runCatching { drawSheet(sheet, code.toBitmap(), dpi = 72).asImageBitmap() }.getOrNull() }
    }
    img?.let {
        Image(
            it, null,
            Modifier.fillMaxWidth().aspectRatio(sheet.paper.wIn / sheet.paper.hIn).border(1.dp, Color(0xFFD2D2D2)).background(Color.White),
            filterQuality = FilterQuality.High,
        )
    }
}

@Composable
fun CodesScreen(codes: List<Design>, onOpen: (Design) -> Unit, onDelete: (Design) -> Unit) {
    var confirm by remember { mutableStateOf<Design?>(null) }
    if (codes.isEmpty()) {
        Box(Modifier.fillMaxSize().padding(32.dp), contentAlignment = Alignment.Center) { Text(stringResource(R.string.no_codes), color = Ink) }
        return
    }
    LazyColumn(contentPadding = PaddingValues(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        itemsIndexed(codes, key = { _, d -> d.id }) { _, d ->
            var thumb by remember(d) { mutableStateOf<ImageBitmap?>(null) }
            LaunchedEffect(d) {
                thumb = withContext(Dispatchers.Default) {
                    runCatching { build(d.payload, d.style, 220, logoPixels(d.logoBytes())).pixels.toBitmap().asImageBitmap() }.getOrNull()
                }
            }
            Section {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(84.dp).clip(RoundedCornerShape(10.dp)).background(Color(0xFFEEE9DF))) {
                        thumb?.let { Image(it, null, Modifier.fillMaxSize().padding(4.dp)) }
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(Modifier.weight(1f)) {
                        Text(kindLabel(d.payload.kind), color = Amber, fontSize = 12.sp)
                        Text(d.name.ifBlank { d.payload.summary() }, fontWeight = FontWeight.SemiBold, maxLines = 2)
                        Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                            Button(onClick = { onOpen(d) }) { Text(stringResource(R.string.open)) }
                            TextButton(onClick = { confirm = d }) { Text(stringResource(R.string.delete)) }
                        }
                    }
                }
            }
        }
    }
    confirm?.let { d ->
        AlertDialog(
            onDismissRequest = { confirm = null },
            text = { Text(stringResource(R.string.delete_q)) },
            confirmButton = { TextButton(onClick = { onDelete(d); confirm = null }) { Text(stringResource(R.string.delete)) } },
            dismissButton = { TextButton(onClick = { confirm = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
}

fun feedbackIntent(like: Boolean): Intent {
    val subject = "Masukaba ${BuildConfig.VERSION_NAME} feedback: ${if (like) "I like it" else "Something's wrong"}"
    val body = "\n\n—\nAndroid ${Build.VERSION.RELEASE}"
    return Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:koolhippollc@gmail.com"))
        .putExtra(Intent.EXTRA_SUBJECT, subject).putExtra(Intent.EXTRA_TEXT, body)
}

@Composable
fun SettingsDialog(onClose: () -> Unit) {
    val ctx = LocalContext.current
    var licenses by remember { mutableStateOf(false) }
    AlertDialog(
        onDismissRequest = onClose,
        confirmButton = { TextButton(onClick = onClose) { Text(stringResource(R.string.close)) } },
        title = { Text("Masukaba ${BuildConfig.VERSION_NAME}", color = Amber, fontWeight = FontWeight.Bold) },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (licenses) {
                    Text(LocalResources.current.openRawResource(R.raw.licenses).bufferedReader().use { it.readText() }, fontSize = 12.sp)
                    return@Column
                }
                Text(stringResource(R.string.feedback), fontWeight = FontWeight.SemiBold)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    for ((like, l) in listOf(true to R.string.like, false to R.string.dislike)) {
                        OutlinedButton(onClick = { runCatching { ctx.startActivity(feedbackIntent(like)) } }) { Text(stringResource(l)) }
                    }
                }
                Text(stringResource(R.string.feedback_note), fontSize = 12.sp)
                HorizontalDivider()
                Text(stringResource(R.string.about), fontWeight = FontWeight.SemiBold)
                Text(stringResource(R.string.about_text))
                Text("© 2026 KoolHippo LLC · " + stringResource(R.string.open_source))
                Text(stringResource(R.string.trademark), fontSize = 12.sp)
                Text(stringResource(R.string.tm_kh), fontSize = 12.sp)
                TextButton(onClick = { licenses = true }) { Text(stringResource(R.string.licenses)) }
            }
        },
    )
}

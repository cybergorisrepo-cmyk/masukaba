// Masukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.masukaba.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.koolhippo.masukaba.R
import com.koolhippo.masukaba.core.Batch

data class BatchOptions(val template: Template = Template.STICKERS, val paper: Paper = Paper.LETTER, val labels: Boolean = true)

/** Progress of a running export: [done] of [total] codes. */
class BatchProgress(val done: Int, val total: Int)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun BatchScreen(
    text: String, onText: (String) -> Unit, rows: List<Batch.Row>, opts: BatchOptions, onOpts: (BatchOptions) -> Unit,
    progress: BatchProgress?, onOpenCsv: () -> Unit, onZip: () -> Unit, onPdf: () -> Unit,
) {
    val good = rows.count { it.payload != null }
    val bad = rows.filter { it.payload == null }
    val busy = progress != null
    Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(14.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Section {
            Text(stringResource(R.string.batch_intro), color = Ink)
            OutlinedTextField(
                value = text, onValueChange = onText, label = { Text(stringResource(R.string.batch_list)) },
                placeholder = { Text("Front door, https://yourshop.com\nMenu, https://yourshop.com/menu") },
                minLines = 6, maxLines = 14, modifier = Modifier.fillMaxWidth(),
            )
            OutlinedButton(onClick = onOpenCsv, enabled = !busy) { Text(stringResource(R.string.open_csv)) }
        }
        if (rows.isNotEmpty()) Section {
            Text(stringResource(R.string.batch_ready, good), fontWeight = FontWeight.Bold, color = OkGreen)
            if (bad.isNotEmpty()) {
                Text(stringResource(R.string.batch_bad, bad.size), fontWeight = FontWeight.SemiBold, color = Warn)
                for (r in bad.take(30)) {
                    Text(
                        "${stringResource(R.string.line)} ${r.line}: ${r.label.take(40)} · ${stringResource(r.error?.let { errorText(it) } ?: R.string.fix_first)}",
                        fontSize = 13.sp, color = Ink,
                    )
                }
            }
            Text(stringResource(R.string.batch_style), fontSize = 13.sp, color = Ink)
        }
        if (good > 0) Section {
            Button(onClick = onZip, enabled = !busy, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.save_zip)) }
            Text(stringResource(R.string.template), fontWeight = FontWeight.SemiBold, color = Ink)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                for (t in listOf(Template.SIGN, Template.FLYER, Template.MINI_SIGN, Template.CARDS, Template.STICKERS)) {
                    FilterChip(selected = opts.template == t, onClick = { onOpts(opts.copy(template = t)) }, label = { Text(templateLabel(t)) })
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                RadioButton(opts.paper == Paper.LETTER, { onOpts(opts.copy(paper = Paper.LETTER)) }); Text("US Letter", color = Ink)
                Spacer(Modifier.width(12.dp))
                RadioButton(opts.paper == Paper.A4, { onOpts(opts.copy(paper = Paper.A4)) }); Text("A4", color = Ink)
            }
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(opts.labels, { onOpts(opts.copy(labels = it)) }); Text(stringResource(R.string.batch_label), color = Ink)
            }
            OutlinedButton(onClick = onPdf, enabled = !busy, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.batch_pdf)) }
            progress?.let {
                Text(stringResource(R.string.working) + " ${it.done}/${it.total}", color = Ink)
                LinearProgressIndicator(progress = { if (it.total == 0) 0f else it.done / it.total.toFloat() }, modifier = Modifier.fillMaxWidth())
            }
        }
    }
}

@Composable
fun templateLabel(t: Template) = stringResource(
    when (t) {
        Template.SIGN -> R.string.t_sign
        Template.TABLE_TENT -> R.string.t_tent
        Template.FLYER -> R.string.t_flyer
        Template.MINI_SIGN -> R.string.t_minisign
        Template.CARDS -> R.string.t_cards
        Template.STICKERS -> R.string.t_stickers
    },
)

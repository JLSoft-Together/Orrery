package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun FilePathLine(path: String, modifier: Modifier = Modifier) {
    Text(
        text = path,
        style = Orrery.type.mono.copy(fontSize = 12.sp, color = Orrery.colors.inkFaint),
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 6.dp).testTag("file-path"),
    )
}

@Composable
fun FileFooter(lang: String?, lines: Int, editing: Boolean, dirty: Boolean, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val parts = listOfNotNull(
        lang?.takeIf { it.isNotEmpty() },
        pluralStringResource(R.plurals.file_lines, lines, lines),
        stringResource(if (editing) R.string.file_editing else R.string.file_read_only),
    )
    Row(
        modifier
            .fillMaxWidth()
            .background(colors.surface)
            .border(Orrery.shape.hairline, colors.line)
            .navigationBarsPadding()
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = parts.joinToString(", "),
            style = Orrery.type.caption.copy(fontSize = 13.sp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f).testTag("file-footer"),
        )
        Spacer(Modifier.width(8.dp))
        OrreryChip(
            tone = if (dirty) ChipTone.Waiting else ChipTone.Done,
            label = stringResource(if (dirty) R.string.file_unsaved else R.string.v_saved),
            icon = if (dirty) Icons.Outlined.Edit else Icons.Rounded.Check,
            modifier = Modifier.testTag("file-state"),
        )
    }
}

@Composable
fun FileConflictBanner(onCopyMine: () -> Unit, onReload: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 8.dp).testTag("conflict-banner")) {
        NoticeCard(tone = NoticeTone.Warning, title = stringResource(R.string.v_file_changed_on_disk))
        Spacer(Modifier.height(8.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            OrreryButton(label = stringResource(R.string.v_copy_mine), onClick = onCopyMine, kind = ButtonKind.Secondary, modifier = Modifier.weight(1f))
            OrreryButton(label = stringResource(R.string.v_reload_discard), onClick = onReload, kind = ButtonKind.Danger, modifier = Modifier.weight(1f).testTag("conflict-reload"))
        }
    }
}

@Composable
fun FileEditor(state: TextFieldState, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val mono = Orrery.type.mono
    val style = remember(colors, mono) { mono.copy(fontSize = 13.sp, lineHeight = 18.sp, color = colors.wellInk) }
    Box(modifier.fillMaxSize().background(colors.well)) {
        BasicTextField(
            state = state,
            textStyle = style,
            cursorBrush = SolidColor(colors.accent),
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None, autoCorrectEnabled = false),
            modifier = Modifier.fillMaxSize().padding(start = 8.dp, end = 8.dp, top = 4.dp).testTag("file-editor"),
        )
    }
}

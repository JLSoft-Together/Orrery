package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.ContentPaste
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import kotlinx.coroutines.launch

@Composable
fun ColumnScope.PasteTab(busy: Boolean, onSubmit: (String) -> Boolean, onScan: () -> Unit) {
    var text by rememberSaveable { mutableStateOf("") }
    var invalid by rememberSaveable { mutableStateOf(false) }
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val submit = { invalid = !onSubmit(text) }
    Text(stringResource(R.string.pair_paste_title), style = Orrery.type.titleSmall, color = Orrery.colors.ink)
    Text(stringResource(R.string.pair_paste_hint), style = Orrery.type.caption, color = Orrery.colors.inkMuted)
    OrreryTextField(
        value = text,
        onValueChange = {
            text = it
            invalid = false
        },
        label = stringResource(R.string.pair_paste_field),
        error = if (invalid) stringResource(R.string.pair_paste_invalid) else null,
        enabled = !busy,
        onImeAction = submit,
        trailing = {
            OrreryIconButton(
                icon = Icons.Rounded.ContentPaste,
                contentDescription = stringResource(R.string.pair_paste_from_clipboard),
                onClick = {
                    scope.launch {
                        val clip = clipboard.getClipEntry()?.clipData
                        val pasted = if (clip != null && clip.itemCount > 0) clip.getItemAt(0).text?.toString() else null
                        if (!pasted.isNullOrBlank()) {
                            text = pasted.trim()
                            invalid = false
                        }
                    }
                },
                modifier = Modifier.testTag("pair-paste-clipboard"),
            )
        },
        modifier = Modifier.fillMaxWidth().testTag("pair-paste-field"),
    )
    Box(Modifier.weight(1f))
    OrreryButton(
        label = stringResource(R.string.pair_code_submit),
        onClick = if (busy || text.isBlank()) null else submit,
        loading = busy,
        modifier = Modifier.testTag("pair-paste-submit"),
    )
    OrreryButton(
        label = stringResource(R.string.pair_scan_button),
        onClick = if (busy) null else onScan,
        kind = ButtonKind.Ghost,
        icon = Icons.Rounded.QrCodeScanner,
        modifier = Modifier.testTag("pair-paste-scan"),
    )
}

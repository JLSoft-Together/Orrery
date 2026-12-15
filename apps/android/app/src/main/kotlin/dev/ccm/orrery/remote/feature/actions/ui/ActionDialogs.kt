package dev.ccm.orrery.remote.feature.actions.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialog
import dev.ccm.orrery.remote.core.kit.OrreryDialogContent
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun StopPromptDialog(paneTitle: String, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryDialog(
        onDismiss = onDismiss,
        title = stringResource(R.string.stop_confirm_title),
        body = stringResource(R.string.stop_confirm_body, paneTitle),
        modifier = Modifier.testTag("stop-prompt"),
    ) { StopButtons(onConfirm, onDismiss) }
}

@Composable
internal fun StopPromptContent(paneTitle: String, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryDialogContent(
        title = stringResource(R.string.stop_confirm_title),
        body = stringResource(R.string.stop_confirm_body, paneTitle),
    ) { StopButtons(onConfirm, onDismiss) }
}

@Composable
private fun StopButtons(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryButton(
        label = stringResource(R.string.cancel),
        onClick = onDismiss,
        kind = ButtonKind.Ghost,
        expand = false,
        modifier = Modifier.testTag("stop-prompt-cancel"),
    )
    OrreryButton(
        label = stringResource(R.string.stop_confirm_action),
        onClick = onConfirm,
        expand = false,
        modifier = Modifier.testTag("stop-prompt-confirm"),
    )
}

@Composable
fun DangerConfirmDialog(text: String, rule: String, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryDialog(
        onDismiss = onDismiss,
        title = stringResource(R.string.danger_confirm_title),
        body = stringResource(R.string.danger_confirm_body, rule),
        modifier = Modifier.testTag("danger-confirm"),
        content = { CommandPreview(text) },
    ) { DangerButtons(onConfirm, onDismiss) }
}

@Composable
internal fun DangerConfirmContent(text: String, rule: String, onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryDialogContent(
        title = stringResource(R.string.danger_confirm_title),
        body = stringResource(R.string.danger_confirm_body, rule),
        content = { CommandPreview(text) },
    ) { DangerButtons(onConfirm, onDismiss) }
}

@Composable
private fun CommandPreview(text: String) {
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    Text(
        text = text,
        style = Orrery.type.mono,
        maxLines = PREVIEW_LINES,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier
            .fillMaxWidth()
            .background(Orrery.colors.well, form)
            .padding(horizontal = 12.dp, vertical = 10.dp)
            .testTag("danger-command"),
    )
}

@Composable
private fun DangerButtons(onConfirm: () -> Unit, onDismiss: () -> Unit) {
    OrreryButton(
        label = stringResource(R.string.cancel),
        onClick = onDismiss,
        kind = ButtonKind.Ghost,
        expand = false,
        modifier = Modifier.testTag("danger-cancel"),
    )
    OrreryButton(
        label = stringResource(R.string.danger_confirm_action),
        onClick = onConfirm,
        kind = ButtonKind.Danger,
        expand = false,
        modifier = Modifier.testTag("danger-confirm-send"),
    )
}

private const val PREVIEW_LINES = 6

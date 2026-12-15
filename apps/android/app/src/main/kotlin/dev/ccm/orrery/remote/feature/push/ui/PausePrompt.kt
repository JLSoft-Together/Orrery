package dev.ccm.orrery.remote.feature.push.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConfirmDialog

@Composable
fun PausePrompt(pausedLabel: String?, onPause: () -> Unit, onResume: () -> Unit, onDismiss: () -> Unit) {
    if (pausedLabel != null) {
        ConfirmDialog(
            title = stringResource(R.string.push_paused_title, pausedLabel),
            body = stringResource(R.string.push_resume_body),
            confirmLabel = stringResource(R.string.push_resume_action),
            cancelLabel = stringResource(R.string.push_pause_cancel),
            onConfirm = onResume,
            onDismiss = onDismiss,
        )
    } else {
        ConfirmDialog(
            title = stringResource(R.string.push_pause_title),
            body = stringResource(R.string.push_pause_body),
            confirmLabel = stringResource(R.string.push_pause_action),
            cancelLabel = stringResource(R.string.push_pause_cancel),
            onConfirm = onPause,
            onDismiss = onDismiss,
        )
    }
}

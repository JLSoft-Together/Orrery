package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialog
import dev.ccm.orrery.remote.core.kit.rememberCountdown
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.store.ConfirmAsk

const val CONFIRM_TTL_MILLIS = 60_000L

@Composable
fun ConfirmAskDialog(confirms: List<ConfirmAsk>, nowMillis: () -> Long, onAnswer: (String, Boolean, () -> Unit) -> Unit) {
    val ask = confirms.firstOrNull() ?: return
    var answering by remember(ask.cid) { mutableStateOf(false) }
    val left by rememberCountdown(ask.receivedAt + CONFIRM_TTL_MILLIS, nowMillis)
    val seconds = (left ?: 0).coerceIn(0, 60)
    val expired = seconds == 0
    val colors = Orrery.colors
    OrreryDialog(
        onDismiss = {},
        title = ask.title,
        dismissible = false,
        body = ask.detail,
        modifier = Modifier.testTag("confirm-ask"),
        content = {
            Column {
                LinearProgressIndicator(
                    progress = { seconds / 60f },
                    modifier = Modifier.fillMaxWidth().height(4.dp),
                    color = colors.accent,
                    trackColor = colors.raised,
                )
                Text(
                    text = stringResource(R.string.confirm_expires, seconds),
                    style = Orrery.type.caption,
                    modifier = Modifier.testTag("confirm-expires"),
                )
                if (confirms.size > 1) {
                    Text(text = stringResource(R.string.confirm_more, confirms.size - 1), style = Orrery.type.caption.copy(color = colors.inkMuted))
                }
            }
        },
    ) {
        OrreryButton(
            label = ask.cancel,
            onClick = if (answering) null else ({ answering = true; onAnswer(ask.cid, false) { answering = false } }),
            kind = ButtonKind.Secondary,
            expand = false,
            modifier = Modifier.testTag("confirm-cancel"),
        )
        OrreryButton(
            label = ask.ok,
            onClick = if (answering || expired) null else ({ answering = true; onAnswer(ask.cid, true) { answering = false } }),
            expand = false,
            modifier = Modifier.testTag("confirm-ok"),
        )
    }
}

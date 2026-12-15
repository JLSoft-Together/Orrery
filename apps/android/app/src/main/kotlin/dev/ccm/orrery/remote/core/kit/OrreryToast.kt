package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.SnackbarData
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryToastHost(state: SnackbarHostState, modifier: Modifier = Modifier) {
    SnackbarHost(hostState = state, modifier = modifier.navigationBarsPadding()) { data -> OrreryToast(data) }
}

@Composable
fun OrreryToastContent(message: String, modifier: Modifier = Modifier, actionLabel: String? = null, onAction: () -> Unit = {}) {
    val colors = Orrery.colors
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    Row(
        modifier = modifier
            .padding(horizontal = 16.dp, vertical = 8.dp)
            .background(colors.control, form)
            .border(Orrery.shape.hairline, colors.lineStrong, form)
            .padding(start = 14.dp, top = 12.dp, end = if (actionLabel == null) 14.dp else 6.dp, bottom = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = message, style = Orrery.type.body, modifier = Modifier.weight(1f, fill = false))
        if (actionLabel != null) {
            OrreryButton(
                label = actionLabel,
                onClick = onAction,
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("toast-action"),
            )
        }
    }
}

@Composable
private fun OrreryToast(data: SnackbarData) {
    OrreryToastContent(
        message = data.visuals.message,
        actionLabel = data.visuals.actionLabel,
        onAction = { data.performAction() },
    )
}

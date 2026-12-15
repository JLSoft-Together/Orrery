package dev.ccm.orrery.remote.feature.actions.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryToastContent
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun MenuChoiceRow(menu: RemoteMenu, enabled: Boolean, onPick: (RemoteMenuItem) -> Unit, modifier: Modifier = Modifier) {
    FlowRow(
        modifier = modifier.testTag("menu-choices"),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        menu.items.filter { it.plainChoice }.forEach { item ->
            OrreryButton(
                label = item.label,
                onClick = if (enabled) ({ onPick(item) }) else null,
                kind = if (item.selected) ButtonKind.Primary else ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.testTag("menu-choice-${item.index}"),
            )
        }
    }
}

@Composable
fun MenuUndoToast(message: String, onUndo: () -> Unit, modifier: Modifier = Modifier) {
    OrreryToastContent(
        message = message,
        actionLabel = stringResource(R.string.chat_undo),
        onAction = onUndo,
        modifier = modifier.testTag("menu-undo"),
    )
}

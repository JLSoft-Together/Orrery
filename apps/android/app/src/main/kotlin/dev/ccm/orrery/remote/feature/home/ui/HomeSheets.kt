package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.domain.MachineCardModel
import dev.ccm.orrery.remote.feature.home.domain.MenuAction

@Composable
private fun SheetRow(title: String, icon: ImageVector, tag: String, tint: Color, onClick: () -> Unit) {
    ListRow(
        title = title,
        leading = { Icon(icon, contentDescription = null, tint = tint) },
        onClick = onClick,
        modifier = Modifier.testTag(tag),
    )
}

@Composable
fun MachineMenuSheet(card: MachineCardModel, onAction: (MenuAction) -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(
            modifier = Modifier.padding(horizontal = Orrery.shape.pad, vertical = Orrery.spacing.sm),
            verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        ) {
            Text(card.title, style = Orrery.type.title, modifier = Modifier.padding(bottom = Orrery.spacing.xs))
            for (action in card.actions) {
                when (action) {
                    MenuAction.Rename -> SheetRow(stringResource(R.string.rename_machine), Icons.Rounded.Edit, "machine-rename", Orrery.colors.inkMuted) { onAction(action) }
                    MenuAction.Reconnect -> SheetRow(stringResource(R.string.home_reconnect), Icons.Rounded.Sync, "machine-reconnect", Orrery.colors.inkMuted) { onAction(action) }
                    MenuAction.Forget -> SheetRow(stringResource(R.string.remove_machine), Icons.Outlined.DeleteOutline, "machine-forget", Orrery.colors.error) { onAction(action) }
                }
            }
        }
    }
}

@Composable
fun DebugMenuSheet(onTerminalSpike: () -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(
            modifier = Modifier.padding(horizontal = Orrery.shape.pad, vertical = Orrery.spacing.sm),
            verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        ) {
            Text(stringResource(R.string.home_debug_menu), style = Orrery.type.title)
            SheetRow(stringResource(R.string.home_terminal_spike), Icons.Rounded.Code, "debug-terminal-spike", Orrery.colors.inkMuted, onTerminalSpike)
        }
    }
}

package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo

data class LivePane(val machineId: String, val pane: TerminalPaneInfo)

@Composable
fun DebugPaneList(panes: List<LivePane>, onOpen: (LivePane) -> Unit, modifier: Modifier = Modifier) {
    Column(modifier) {
        SectionLabel(stringResource(R.string.terminal_debug_panes), count = panes.size)
        if (panes.isEmpty()) {
            Text(stringResource(R.string.terminal_debug_none), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
        }
        for (p in panes) {
            ListRow(
                title = p.pane.title,
                subtitle = "${p.pane.key} ${p.pane.sessionId.orEmpty()}",
                onClick = { onOpen(p) },
                modifier = Modifier.testTag("live-${p.pane.key}"),
            )
        }
    }
}

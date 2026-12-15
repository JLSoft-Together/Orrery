package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.resolvePane

val ListDetailMinWidth: Dp = 720.dp

@Composable
fun WorkspaceListDetail(
    tab: TabInfo,
    paneKey: String?,
    facts: Map<String, PaneFacts>,
    onSelectPane: (String) -> Unit,
    onOpen: (PaneInfo) -> Unit,
    onActions: (PaneInfo) -> Unit,
    modifier: Modifier = Modifier,
) {
    val selected = resolvePane(tab, paneKey)
    Row(modifier.fillMaxSize().testTag("workspace-list-detail")) {
        LazyColumn(
            modifier = Modifier.width(340.dp).fillMaxHeight(),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(tab.panes, key = { it.key }) { pane ->
                PaneRow(pane, selected = pane.key == selected?.key, onClick = { onSelectPane(pane.key) })
            }
        }
        Box(Modifier.width(Orrery.shape.hairline).fillMaxHeight().background(Orrery.colors.line))
        Box(Modifier.weight(1f).fillMaxHeight()) {
            if (selected == null) {
                EmptyState(title = stringResource(R.string.mission_empty))
            } else {
                Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(24.dp)) {
                    PaneCard(
                        pane = selected,
                        facts = selected.terminalId?.let { facts[it] } ?: PaneFacts.None,
                        onOpen = { onOpen(selected) },
                        onLongPress = { onActions(selected) },
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
    }
}

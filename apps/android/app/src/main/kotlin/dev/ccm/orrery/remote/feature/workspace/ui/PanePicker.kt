package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.agentColor
import dev.ccm.orrery.remote.core.kit.agentLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo

@Composable
fun PanePickerButton(pane: PaneInfo, tabName: String, onClick: () -> Unit, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val description = stringResource(R.string.pane_sheet_open)
    Row(
        modifier = modifier
            .background(colors.control, CircleShape)
            .border(Orrery.shape.hairline, colors.lineStrong, CircleShape)
            .clickable(role = Role.Button, onClickLabel = description, onClick = onClick)
            .testTag("pane-picker")
            .padding(start = 12.dp, top = 8.dp, end = 8.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        androidx.compose.foundation.layout.Box(Modifier.size(8.dp).background(agentColor(pane.agent), CircleShape))
        Spacer(Modifier.width(8.dp))
        Text(
            text = "${agentLabel(pane.agent)}, $tabName",
            style = Orrery.type.bodyStrong,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f, fill = false),
        )
        Icon(Icons.Rounded.KeyboardArrowDown, contentDescription = null, modifier = Modifier.size(20.dp), tint = colors.inkMuted)
    }
}

@Composable
fun PaneSheet(tab: TabInfo, currentKey: String, onPick: (PaneInfo) -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(Modifier.padding(horizontal = Orrery.shape.pad)) {
            Text(
                text = stringResource(R.string.pane_sheet_title, tab.displayName),
                style = Orrery.type.title,
                modifier = Modifier.padding(top = 4.dp, bottom = 12.dp),
            )
            LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                items(tab.panes, key = { it.key }) { pane ->
                    PaneRow(pane, selected = pane.key == currentKey, onClick = { onPick(pane) })
                }
            }
        }
    }
}

@Composable
fun PaneRow(pane: PaneInfo, selected: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    ListRow(
        title = pane.title,
        subtitle = agentLabel(pane.agent),
        selected = selected,
        leading = { AgentTile(pane.agent, size = 40.dp) },
        trailing = { RailChip(pane.rail.toKit()) },
        onClick = onClick,
        modifier = modifier.testTag("pane-row-${pane.key}"),
    )
}

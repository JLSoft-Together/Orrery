package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoMode
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.MissionFilter
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.matches

@Composable
private fun filterName(filter: MissionFilter): String = stringResource(
    when (filter) {
        MissionFilter.All -> R.string.filter_all
        MissionFilter.Needs -> R.string.filter_needs
        MissionFilter.Running -> R.string.filter_running
        MissionFilter.Done -> R.string.filter_done
        MissionFilter.Idle -> R.string.filter_idle
    },
)

@Composable
fun MissionGrid(
    entries: List<Pair<TabInfo, PaneInfo>>,
    facts: Map<String, PaneFacts>,
    showTabCaption: Boolean,
    onOpen: (TabInfo, PaneInfo) -> Unit,
    onActions: (TabInfo, PaneInfo) -> Unit,
    modifier: Modifier = Modifier,
    bottomPadding: androidx.compose.ui.unit.Dp = 96.dp,
) {
    var filter by rememberSaveable { mutableStateOf(MissionFilter.All) }
    val visible = entries.filter { matches(filter, it.second) }
    val colors = Orrery.colors
    Column(modifier.fillMaxSize()) {
        LazyRow(
            modifier = Modifier.fillMaxWidth(),
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            items(MissionFilter.entries, key = { it.name }) { item ->
                val count = entries.count { matches(item, it.second) }
                OrreryFilterChip(
                    label = filterName(item) + ", " + count,
                    selected = filter == item,
                    onClick = { filter = item },
                    modifier = Modifier.testTag("filter-${item.name.lowercase()}"),
                    leading = when (item) {
                        MissionFilter.Running -> ({ Icon(Icons.Rounded.AutoMode, contentDescription = null, modifier = Modifier.size(16.dp), tint = colors.working) })
                        MissionFilter.Needs -> ({ Icon(Icons.Rounded.Schedule, contentDescription = null, modifier = Modifier.size(16.dp), tint = colors.waiting) })
                        else -> null
                    },
                )
            }
        }
        if (visible.isEmpty()) {
            Box(Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
                Text(stringResource(R.string.mission_empty), style = Orrery.type.body.copy(color = colors.inkMuted))
            }
        } else {
            LazyVerticalGrid(
                columns = GridCells.Adaptive(minSize = 150.dp),
                modifier = Modifier.weight(1f).testTag("mission-grid"),
                contentPadding = PaddingValues(start = 16.dp, top = 4.dp, end = 16.dp, bottom = bottomPadding),
                horizontalArrangement = GridArrangement,
                verticalArrangement = GridArrangement,
            ) {
                items(visible, key = { it.second.key }) { (tab, pane) ->
                    PaneGridCard(
                        pane = pane,
                        facts = pane.terminalId?.let { facts[it] } ?: PaneFacts.None,
                        caption = if (showTabCaption) tab.displayName else null,
                        onOpen = { onOpen(tab, pane) },
                        onLongPress = { onActions(tab, pane) },
                        modifier = Modifier.height(GridCardHeight),
                    )
                }
            }
        }
    }
}

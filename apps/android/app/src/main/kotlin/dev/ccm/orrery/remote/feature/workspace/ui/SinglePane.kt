package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.agentColor
import dev.ccm.orrery.remote.core.kit.agentLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.paneChipLabels
import dev.ccm.orrery.remote.feature.workspace.domain.paneIndex
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.launch

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SinglePane(
    tab: TabInfo,
    paneKey: String?,
    facts: Map<String, PaneFacts>,
    onSelectPane: (String) -> Unit,
    onOpen: (PaneInfo) -> Unit,
    onActions: (PaneInfo) -> Unit,
    onRefresh: suspend () -> Unit,
    modifier: Modifier = Modifier,
) {
    val panes = tab.panes
    if (panes.isEmpty()) {
        EmptyState(title = stringResource(R.string.mission_empty), modifier = modifier)
        return
    }
    val index = paneIndex(tab, paneKey).coerceIn(0, panes.lastIndex)
    val pager = rememberPagerState(initialPage = index) { panes.size }
    val scope = androidx.compose.runtime.rememberCoroutineScope()
    LaunchedEffect(index, panes.size) {
        if (pager.currentPage != index && !pager.isScrollInProgress) pager.animateScrollToPage(index)
    }
    val latestPanes = rememberUpdatedState(panes)
    val latestSelect = rememberUpdatedState(onSelectPane)
    LaunchedEffect(pager) {
        snapshotFlow { pager.settledPage }.distinctUntilChanged().drop(1).collect { page ->
            latestPanes.value.getOrNull(page)?.let { latestSelect.value(it.key) }
        }
    }
    val labels = remember(panes) { paneChipLabels(panes, ::agentLabel) }
    Column(modifier.fillMaxSize()) {
        LazyRow(
            modifier = Modifier.fillMaxWidth(),
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
            horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(8.dp),
        ) {
            itemsIndexed(panes, key = { _, pane -> pane.key }) { i, pane ->
                OrreryFilterChip(
                    label = labels[i],
                    selected = i == index,
                    onClick = { scope.launch { pager.animateScrollToPage(i) } },
                    modifier = Modifier.testTag("pane-chip-${pane.key}"),
                    leading = { Box(Modifier.size(8.dp).background(agentColor(pane.agent), CircleShape)) },
                )
            }
        }
        HorizontalPager(state = pager, modifier = Modifier.weight(1f), key = { panes[it].key }) { page ->
            val pane = panes[page]
            var refreshing by remember { mutableStateOf(false) }
            LaunchedEffect(refreshing) {
                if (refreshing) {
                    onRefresh()
                    delay(REFRESH_MIN_MILLIS)
                    refreshing = false
                }
            }
            PullToRefreshBox(isRefreshing = refreshing, onRefresh = { refreshing = true }) {
                Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 24.dp)) {
                    PaneCard(
                        pane = pane,
                        facts = pane.terminalId?.let { facts[it] } ?: PaneFacts.None,
                        onOpen = { onOpen(pane) },
                        onLongPress = { onActions(pane) },
                    )
                    Text(
                        text = paneHint(panes.size),
                        style = Orrery.type.caption.copy(color = Orrery.colors.inkFaint),
                        textAlign = TextAlign.Center,
                        modifier = Modifier.fillMaxWidth().padding(top = 12.dp),
                    )
                }
            }
        }
    }
}

private const val REFRESH_MIN_MILLIS = 400L

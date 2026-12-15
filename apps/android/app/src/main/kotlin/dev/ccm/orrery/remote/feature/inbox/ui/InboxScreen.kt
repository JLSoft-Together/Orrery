package dev.ccm.orrery.remote.feature.inbox.ui

import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.domain.InboxRow

@Composable
fun InboxScreen(
    machineId: String,
    vm: InboxViewModel,
    nowMillis: () -> Long,
    onOpen: (InboxTarget) -> Unit,
    actions: @Composable () -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val now by rememberNowMillis(active = ui.groups.isNotEmpty(), clock = nowMillis)
    Column(modifier.fillMaxSize().statusBarsPadding()) {
        OrreryTopBar(title = stringResource(R.string.inbox), actions = { actions() })
        when {
            ui.loading -> SkeletonRows(Modifier.fillMaxSize(), count = 5, rowHeight = 76.dp)
            ui.groups.isEmpty() -> EmptyState(
                title = stringResource(R.string.inbox_empty),
                body = stringResource(R.string.inbox_empty_hint),
                modifier = Modifier.testTag("inbox-empty"),
            )
            else -> LazyColumn(
                Modifier.fillMaxSize().testTag("inbox-list"),
                contentPadding = PaddingValues(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 24.dp),
            ) {
                for ((group, rows) in ui.groups) {
                    item(key = "g-$group", contentType = "head") {
                        Text(
                            groupLabel(group),
                            style = Orrery.type.label,
                            modifier = Modifier.padding(start = 4.dp, top = 12.dp, bottom = 6.dp).testTag("inbox-group-$group"),
                        )
                    }
                    items(rows, key = { "r-${it.pane.key}" }, contentType = { "row" }) { row ->
                        InboxTile(row, now, Modifier.padding(bottom = 8.dp)) {
                            onOpen(InboxTarget(machineId, row.pane.key, row.pane.sessionId, row.pane.isAgent && ui.chatEnabled))
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun InboxTile(row: InboxRow, now: Long, modifier: Modifier, onClick: () -> Unit) {
    OrreryCard(modifier = modifier.testTag("inbox-${row.pane.key}"), onClick = onClick, padding = PaddingValues(14.dp)) {
        Column {
            PaneHead(
                agent = row.pane.agent,
                title = row.pane.title,
                subtitle = "${row.tab.displayName}, ${reasonLabel(row)}${ageSuffix(row.sinceMillis, now)}",
                rail = row.pane.rail,
            )
        }
    }
}

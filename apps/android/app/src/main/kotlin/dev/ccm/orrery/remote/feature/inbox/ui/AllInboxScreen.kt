package dev.ccm.orrery.remote.feature.inbox.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.OpenInNew
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ExpandableText
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.domain.AllInboxRow

@Composable
fun AllInboxScreen(
    vm: AllInboxViewModel,
    nowMillis: () -> Long,
    onBack: () -> Unit,
    onOpen: (InboxTarget) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val now by rememberNowMillis(active = !ui.inbox.isEmpty, clock = nowMillis)
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    Box(modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize().statusBarsPadding()) {
            OrreryTopBar(title = stringResource(R.string.all_inbox_title), onBack = onBack, backDescription = stringResource(R.string.back))
            when {
                ui.loading -> SkeletonRows(Modifier.fillMaxSize(), count = 4, rowHeight = 120.dp)
                ui.inbox.isEmpty -> EmptyState(
                    title = stringResource(R.string.inbox_empty),
                    body = stringResource(R.string.inbox_empty_hint),
                    modifier = Modifier.testTag("all-empty"),
                )
                else -> LazyColumn(
                    Modifier.fillMaxSize().testTag("all-list"),
                    contentPadding = navBarContentPadding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 24.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(ui.inbox.rows, key = { it.key }, contentType = { "row" }) { item ->
                        AllInboxTile(item, now, onPick = vm::pick, onOpen = {
                            onOpen(InboxTarget(item.machineId, item.row.pane.key, item.row.pane.sessionId, item.row.pane.isAgent && item.chatEnabled))
                        })
                    }
                }
            }
        }
        MenuUndoHost(vm.answerer, Modifier.align(Alignment.BottomCenter).padding(horizontal = 16.dp))
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AllInboxTile(
    item: AllInboxRow,
    now: Long,
    onPick: (AllInboxRow, dev.ccm.orrery.remote.remote.command.RemoteMenuItem) -> Unit,
    onOpen: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val row = item.row
    OrreryCard(modifier = modifier.testTag("all-${item.key}")) {
        Column {
            PaneHead(
                agent = row.pane.agent,
                title = item.machineName,
                subtitle = "${row.tab.displayName}, ${row.pane.title}${ageSuffix(row.sinceMillis, now)}",
                rail = row.pane.rail,
            )
            ExpandableText(questionBody(row), modifier = Modifier.padding(top = 8.dp), style = Orrery.type.titleSmall)
            if (!item.live) {
                Text(stringResource(R.string.all_inbox_stale), style = Orrery.type.caption, modifier = Modifier.padding(top = 6.dp).testTag("all-stale"))
            }
            FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (choice in item.inlineChoices) {
                    OrreryButton(
                        label = choice.label,
                        onClick = { onPick(item, choice) },
                        kind = ButtonKind.Secondary,
                        expand = false,
                        modifier = Modifier.testTag("all-pick-${choice.index}"),
                    )
                }
                OrreryButton(
                    label = stringResource(R.string.all_inbox_open_pane),
                    onClick = onOpen,
                    icon = Icons.AutoMirrored.Rounded.OpenInNew,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("all-open"),
                )
            }
        }
    }
}

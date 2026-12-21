package dev.ccm.orrery.remote.feature.needsyou.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.OpenInNew
import androidx.compose.material.icons.rounded.Inbox
import androidx.compose.material.icons.rounded.Snooze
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
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ExpandableText
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.RailChip
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost
import dev.ccm.orrery.remote.feature.inbox.api.NeedsItem
import dev.ccm.orrery.remote.feature.needsyou.domain.NeedsRow
import dev.ccm.orrery.remote.feature.needsyou.domain.clashArgs

class NeedsActions(
    val onBack: () -> Unit,
    val onAllInbox: () -> Unit,
    val onOpenPane: (NeedsItem) -> Unit,
    val onOpenMachine: (String) -> Unit,
    val onPick: (NeedsItem, Int) -> Unit,
    val onSnooze: (NeedsItem) -> Unit,
)

@Composable
fun NeedsYouScreen(vm: NeedsYouViewModel, nowMillis: () -> Long, actions: NeedsActions, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val now by rememberNowMillis(active = ui.rows.isNotEmpty(), clock = nowMillis)
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    Box(modifier.fillMaxSize()) {
        Column(Modifier.fillMaxSize().statusBarsPadding()) {
            OrreryTopBar(
                title = stringResource(R.string.needs_title),
                subtitle = if (ui.count > 0) stringResource(R.string.needs_you_count, ui.count) else null,
                onBack = actions.onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    OrreryIconButton(Icons.Rounded.Inbox, stringResource(R.string.needs_all_inbox), actions.onAllInbox, Modifier.testTag("needs-all"))
                },
            )
            when {
                ui.loading -> SkeletonRows(Modifier.fillMaxSize(), count = 4, rowHeight = 120.dp)
                ui.rows.isEmpty() -> EmptyState(
                    title = stringResource(R.string.inbox_empty),
                    body = stringResource(R.string.inbox_empty_hint),
                    modifier = Modifier.testTag("needs-empty"),
                )
                else -> LazyColumn(
                    Modifier.fillMaxSize().testTag("needs-list"),
                    contentPadding = navBarContentPadding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 24.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    items(ui.rows, key = { it.key }, contentType = { it::class.simpleName }) { row ->
                        when (row) {
                            is NeedsRow.Pane -> NeedsTile(row.item, now, actions)
                            is NeedsRow.Pushed -> PushedTile(row, actions)
                        }
                    }
                }
            }
        }
        MenuUndoHost(vm.answerer, Modifier.align(Alignment.BottomCenter).padding(horizontal = 16.dp))
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

private fun railOf(rail: String): RailState = when (rail) {
    "failed" -> RailState.Failed
    "asked" -> RailState.Asked
    "working" -> RailState.Working
    "subagents" -> RailState.Subagents
    else -> RailState.Idle
}

@Composable
private fun reasonText(item: NeedsItem): String {
    if (item.reason in setOf("menu", "question", "permission")) item.text?.takeIf { it.isNotEmpty() }?.let { return it }
    return stringResource(
        when (item.reason) {
            "menu" -> R.string.inbox_reason_menu
            "permission" -> R.string.inbox_reason_permission
            "question" -> R.string.inbox_reason_question
            "clash" -> R.string.inbox_reason_clash
            "failed" -> R.string.inbox_reason_failed
            "loop" -> R.string.inbox_reason_loop
            "checks" -> R.string.inbox_reason_checks
            else -> R.string.inbox_reason_stuck
        },
        *(if (item.reason == "clash") clashArgs(item).toTypedArray<Any>() else emptyArray()),
    )
}

@Composable
private fun age(since: Long?, now: Long): String {
    if (since == null) return ""
    val minutes = ((now - since) / 60_000L).toInt().coerceAtLeast(0)
    return ", " + if (minutes >= 60) stringResource(R.string.duration_hours, minutes / 60) else stringResource(R.string.duration_minutes, minutes)
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun NeedsTile(item: NeedsItem, now: Long, actions: NeedsActions, modifier: Modifier = Modifier) {
    OrreryCard(modifier.testTag("needs-${item.key}")) {
        Column(Modifier.fillMaxWidth()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                AgentTile(item.agent, size = 32.dp)
                Spacer(Modifier.width(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(item.machineName, style = Orrery.type.label.copy(color = Orrery.colors.accentInk), maxLines = 1, modifier = Modifier.testTag("needs-machine"))
                    Text("${item.tab}, ${item.title}${age(item.sinceMillis, now)}", style = Orrery.type.caption, maxLines = 1)
                }
                Spacer(Modifier.width(8.dp))
                RailChip(railOf(item.rail), dense = true)
            }
            ExpandableText(reasonText(item), modifier = Modifier.padding(top = 8.dp), style = Orrery.type.titleSmall)
            if (!item.live) {
                Text(stringResource(R.string.all_inbox_stale), style = Orrery.type.caption, modifier = Modifier.padding(top = 6.dp).testTag("needs-stale"))
            }
            FlowRow(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                for (choice in item.choices) {
                    OrreryButton(choice.label, { actions.onPick(item, choice.index) }, Modifier.testTag("needs-pick-${choice.index}"), kind = ButtonKind.Secondary, expand = false)
                }
                if (item.canSnooze) {
                    OrreryButton(
                        label = stringResource(R.string.queue_snooze),
                        onClick = { actions.onSnooze(item) },
                        icon = Icons.Rounded.Snooze,
                        kind = ButtonKind.Ghost,
                        expand = false,
                        modifier = Modifier.testTag("needs-snooze"),
                    )
                }
                OrreryButton(
                    label = stringResource(R.string.all_inbox_open_pane),
                    onClick = { actions.onOpenPane(item) },
                    icon = Icons.AutoMirrored.Rounded.OpenInNew,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("needs-open"),
                )
            }
        }
    }
}

@Composable
private fun PushedTile(row: NeedsRow.Pushed, actions: NeedsActions) {
    OrreryCard(Modifier.testTag("needs-${row.key}"), onClick = { actions.onOpenMachine(row.machineId) }) {
        Column(Modifier.fillMaxWidth()) {
            Text(stringResource(R.string.needs_pushed, row.machineName, row.count), style = Orrery.type.titleSmall)
            Text(stringResource(R.string.all_inbox_stale), style = Orrery.type.caption, modifier = Modifier.padding(top = 4.dp))
        }
    }
}

package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Info
import androidx.compose.material.icons.outlined.ViewAgenda
import androidx.compose.material.icons.automirrored.rounded.ViewList
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.LinkPill
import dev.ccm.orrery.remote.core.kit.LoadingState
import dev.ccm.orrery.remote.core.kit.NameDialog
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.core.kit.ViewModeButton
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.kit.railLook
import dev.ccm.orrery.remote.core.kit.resolve
import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.MAX_SESSION_ALIAS
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorScreenState
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.groupByState
import dev.ccm.orrery.remote.feature.monitor.domain.megabytes
import dev.ccm.orrery.remote.remote.store.SizeLimit
import dev.ccm.orrery.remote.remote.store.SnapshotTrim

class MonitorActions(
    val onSelect: (MonitorFilter) -> Unit,
    val onToggleMode: () -> Unit,
    val onOpenDetail: (MonitorSession) -> Unit,
    val onAskRename: (MonitorSession) -> Unit,
    val onRetry: () -> Unit,
    val onSubmitRename: (String) -> Unit,
    val onDismissRename: () -> Unit,
    val onAdopt: (MonitorSession) -> Unit = {},
)

@Composable
fun MonitorScreen(
    state: MonitorScreenState,
    nowMillis: Long,
    actions: MonitorActions,
    modifier: Modifier = Modifier,
    snackbar: SnackbarHostState? = null,
    topBar: Boolean = true,
) {
    val alternate = state.mode == ViewMode.Alternate
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            if (topBar) {
                OrreryTopBar(
                    title = state.machineName,
                    actions = {
                        LinkPill(state.link, latencyMs = state.latencyMs)
                        ViewModeButton(
                            alternate = alternate,
                            primaryIcon = Icons.Outlined.ViewAgenda,
                            alternateIcon = Icons.AutoMirrored.Rounded.ViewList,
                            contentDescription = stringResource(if (alternate) R.string.view_mode_to_cards else R.string.view_mode_to_compact),
                            onClick = actions.onToggleMode,
                            modifier = Modifier.testTag("monitor-view-mode"),
                        )
                        Spacer(Modifier.width(4.dp))
                    },
                )
            }
            SizeNotice(state.limit, state.trimmed, actions.onRetry)
            Box(Modifier.weight(1f).fillMaxWidth()) {
                val sessions = state.sessions
                when {
                    sessions == null -> if (state.loadFailed) {
                        ErrorState(onRetry = actions.onRetry, modifier = Modifier.testTag("monitor-load-failed"))
                    } else {
                        LoadingState()
                    }
                    sessions.isEmpty() -> if (state.limit == null) EmptyState(title = stringResource(R.string.v_monitor_empty))
                    else -> MonitorList(state, sessions, nowMillis, alternate, actions)
                }
            }
        }
        if (snackbar != null) {
            OrreryToastHost(snackbar, Modifier.align(Alignment.BottomCenter).padding(16.dp))
        }
    }
    val renaming = state.renaming
    if (renaming != null) {
        NameDialog(
            title = stringResource(R.string.rename_session),
            initial = renaming.alias.orEmpty(),
            maxLength = MAX_SESSION_ALIAS,
            hint = stringResource(R.string.rename_session_hint),
            onSubmit = actions.onSubmitRename,
            onDismiss = actions.onDismissRename,
        )
    }
}

@Composable
private fun MonitorList(
    state: MonitorScreenState,
    sessions: List<MonitorSession>,
    nowMillis: Long,
    alternate: Boolean,
    actions: MonitorActions,
) {
    Column(Modifier.fillMaxSize()) {
        Box(Modifier.fillMaxWidth().quietSize()) {
            if (!alternate) {
                LazyRow(
                    modifier = Modifier.height(52.dp),
                    contentPadding = PaddingValues(horizontal = 16.dp, vertical = 6.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    items(MonitorFilter.entries.toList(), key = { it.name }) { f ->
                        OrreryFilterChip(
                            label = filterLabel(f, state.counts[f] ?: 0),
                            selected = f == state.filter,
                            onClick = { actions.onSelect(f) },
                            modifier = Modifier.testTag("mon-filter-${f.name.lowercase()}"),
                        )
                    }
                }
            }
        }
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, top = 4.dp, end = 16.dp, bottom = 24.dp),
            verticalArrangement = Arrangement.spacedBy(if (alternate) 0.dp else 10.dp),
        ) {
            if (alternate) {
                items(groupByState(sessions), key = { it.state.name }) { group ->
                    GroupHeader(group.state, group.sessions.size)
                    OrreryCard(padding = PaddingValues(0.dp)) {
                        Column {
                            group.sessions.forEachIndexed { index, s ->
                                SessionRow(s, nowMillis, first = index == 0, onClick = { actions.onOpenDetail(s) }, onLongClick = { actions.onAskRename(s) }, external = s.terminalId in state.external)
                            }
                        }
                    }
                }
            } else {
                val shown = state.shown
                if (shown.isEmpty()) {
                    item(key = "empty") {
                        Text(
                            text = stringResource(R.string.mon_filter_empty),
                            style = Orrery.type.body.copy(color = Orrery.colors.inkMuted, textAlign = TextAlign.Center),
                            modifier = Modifier.fillMaxWidth().padding(top = 48.dp),
                        )
                    }
                } else {
                    items(shown, key = { it.terminalId }) { s ->
                        SessionCard(
                            s,
                            nowMillis,
                            onClick = { actions.onOpenDetail(s) },
                            onLongClick = { actions.onAskRename(s) },
                            external = s.terminalId in state.external,
                            onAdopt = if (state.adoptable(s.terminalId)) ({ actions.onAdopt(s) }) else null,
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun GroupHeader(state: dev.ccm.orrery.remote.core.kit.RailState, count: Int) {
    val look = railLook(state)
    val tint = look.tone.resolve(Orrery.colors)
    Row(Modifier.padding(start = 4.dp, top = 16.dp, end = 4.dp, bottom = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        Icon(look.icon, contentDescription = null, modifier = Modifier.size(16.dp), tint = tint)
        Spacer(Modifier.width(6.dp))
        Text(text = "${stringResource(look.label)}, $count".uppercase(), style = Orrery.type.section.copy(color = tint))
    }
}

@Composable
fun SizeNotice(limit: SizeLimit?, trimmed: SnapshotTrim?, onRetry: () -> Unit, modifier: Modifier = Modifier) {
    if (limit != null) {
        val size = if (limit.bytes > 0) megabytes(limit.bytes) else "> 1 MB"
        NoticeCard(
            tone = NoticeTone.Error,
            title = stringResource(R.string.mon_limit_title),
            body = stringResource(R.string.mon_limit_body, size, megabytes(limit.max)),
            modifier = modifier.padding(start = 16.dp, top = 4.dp, end = 16.dp, bottom = 8.dp).testTag("monitor-limit"),
            trailing = { OrreryButton(label = stringResource(R.string.retry), onClick = onRetry, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("monitor-limit-retry")) },
        )
        return
    }
    if (trimmed == null) return
    Row(modifier.padding(start = 20.dp, top = 2.dp, end = 20.dp, bottom = 6.dp).testTag("monitor-trimmed"), verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.Outlined.Info, contentDescription = null, modifier = Modifier.size(16.dp), tint = Orrery.colors.inkMuted)
        Spacer(Modifier.width(6.dp))
        Text(text = stringResource(R.string.mon_trimmed), style = Orrery.type.caption, modifier = Modifier.weight(1f))
    }
}

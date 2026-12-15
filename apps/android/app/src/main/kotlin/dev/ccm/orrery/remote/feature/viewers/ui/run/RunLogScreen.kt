package dev.ccm.orrery.remote.feature.viewers.ui.run

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.BugReport
import androidx.compose.material.icons.outlined.SmartToy
import androidx.compose.material.icons.automirrored.rounded.Subject
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonLines
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogLine

@Composable
fun RunLogScreen(
    vm: RunLogViewModel,
    title: String,
    onBack: () -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val pick by vm.pick.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    LaunchedEffect(vm) { vm.opens.collect(onOpenChat) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = "${stringResource(R.string.run_log_title)}, $title", onBack = onBack, backDescription = stringResource(R.string.back))
            LazyRow(contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(RunLogStreams, key = { it ?: "all" }) { stream ->
                    OrreryFilterChip(
                        label = stream ?: stringResource(R.string.run_log_all),
                        selected = ui.stream == stream,
                        onClick = { vm.pickStream(stream) },
                        modifier = Modifier.testTag("run-log-stream-${stream ?: "all"}"),
                    )
                }
            }
            Box(Modifier.weight(1f).fillMaxWidth()) { LogBody(ui, vm) }
            if (ui.hasCrash) {
                OrreryButton(
                    label = stringResource(R.string.run_log_send_crash),
                    onClick = vm::sendCrash,
                    icon = Icons.Outlined.BugReport,
                    modifier = Modifier.navigationBarsPadding().padding(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 8.dp).testTag("run-log-send-crash"),
                )
            }
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
    val panes = pick
    if (panes != null) {
        OrreryBottomSheet(onDismiss = vm::dismissPick) {
            Column(Modifier.padding(start = 16.dp, end = 16.dp, bottom = 12.dp)) {
                Text(stringResource(R.string.run_log_pick_agent), style = Orrery.type.title, modifier = Modifier.padding(bottom = 8.dp))
                for (pane in panes) {
                    ListRow(
                        title = pane.title,
                        subtitle = pane.branch,
                        leading = { Icon(Icons.Outlined.SmartToy, contentDescription = null, tint = Orrery.colors.inkMuted) },
                        onClick = { vm.pickPane(pane.key) },
                        modifier = Modifier.padding(bottom = 8.dp).testTag("crash-pane-${pane.key}"),
                    )
                }
            }
        }
    }
}

@Composable
private fun LogBody(ui: RunLogUi, vm: RunLogViewModel) {
    val error = ui.error
    when {
        error != null && ui.lines.isEmpty() -> ErrorState(onRetry = vm::retry, body = vm.errorText(error).asString())
        ui.loading -> SkeletonLines(Modifier.fillMaxSize(), count = 14, lineHeight = 11.dp, gap = 10.dp)
        ui.visible.isEmpty() -> EmptyState(
            title = stringResource(R.string.run_log_empty),
            art = { Icon(Icons.AutoMirrored.Rounded.Subject, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
        )
        else -> LogList(ui)
    }
}

@Composable
private fun LogList(ui: RunLogUi) {
    val lines = ui.visible
    val state = rememberLazyListState()
    val near by remember { derivedStateOf { state.layoutInfo.let { (it.visibleItemsInfo.lastOrNull()?.index ?: -1) >= it.totalItemsCount - 4 } } }
    var follow by remember { mutableStateOf(true) }
    val extra = if (ui.gap) 1 else 0
    LaunchedEffect(state) { snapshotFlow { near }.collect { follow = it } }
    LaunchedEffect(lines.size) { if (follow) state.scrollToItem(lines.size + extra - 1) }
    LazyColumn(state = state, modifier = Modifier.fillMaxSize().testTag("run-log-list"), contentPadding = PaddingValues(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 12.dp)) {
        if (ui.gap) {
            item(key = "gap") {
                Text(stringResource(R.string.run_log_gap), style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted), modifier = Modifier.padding(bottom = 6.dp))
            }
        }
        items(lines, key = { it.n }) { line -> RunLogRow(line) }
    }
}

@Composable
fun RunLogRow(line: RunLogLine, modifier: Modifier = Modifier) {
    val failed = Orrery.colors.error
    val color = if (line.crash) failed else runLevelColor(line.level)
    val text = Orrery.type.mono.copy(fontSize = 11.5.sp, lineHeight = 15.sp, color = color, fontWeight = if (line.crash) FontWeight.SemiBold else FontWeight.Normal)
    if (!line.crash) {
        Text(line.text, style = text, modifier = modifier)
        return
    }
    Text(
        text = line.text,
        style = text,
        modifier = modifier
            .fillMaxWidth()
            .testTag("crash-${line.n}")
            .background(failed.copy(alpha = 0.10f))
            .drawBehind { drawRect(failed, size = Size(3.dp.toPx(), size.height)) }
            .padding(start = 9.dp),
    )
}

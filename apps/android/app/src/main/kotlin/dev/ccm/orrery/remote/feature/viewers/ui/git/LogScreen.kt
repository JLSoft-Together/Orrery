package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.History
import androidx.compose.material.icons.rounded.CallSplit
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.LoadingState
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.git.LogCommit
import dev.ccm.orrery.remote.feature.viewers.ui.viewerErrorText

@Composable
fun LogScreen(
    vm: LogViewModel,
    onBack: () -> Unit,
    onOpenCommit: (LogCommit) -> Unit,
    onOpenBranches: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    Column(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        OrreryTopBar(
            title = stringResource(R.string.v_git_log),
            onBack = onBack,
            backDescription = stringResource(R.string.back),
            actions = {
                OrreryIconButton(
                    icon = Icons.Rounded.CallSplit,
                    contentDescription = stringResource(R.string.v_branches),
                    onClick = onOpenBranches,
                    modifier = Modifier.testTag("open-branches"),
                )
            },
        )
        val error = ui.error
        when {
            ui.commits.isEmpty() && ui.loading -> LoadingState()
            ui.commits.isEmpty() && error != null -> ErrorState(onRetry = vm::reload, body = viewerErrorText(error).asString(), retryLabel = stringResource(R.string.v_retry))
            ui.commits.isEmpty() -> EmptyState(
                title = stringResource(R.string.v_no_commits),
                art = { Icon(Icons.Outlined.History, contentDescription = null, tint = Orrery.colors.inkFaint) },
            )
            else -> CommitList(ui, vm, onOpenCommit)
        }
    }
}

@Composable
private fun CommitList(ui: LogUi, vm: LogViewModel, onOpen: (LogCommit) -> Unit) {
    val listState = rememberLazyListState()
    LaunchedEffect(listState) {
        snapshotFlow { listState.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: 0 }.collect(vm::onVisible)
    }
    PullToRefreshBox(isRefreshing = ui.loading && ui.commits.isNotEmpty() && !ui.more, onRefresh = vm::reload, modifier = Modifier.fillMaxSize()) {
        LazyColumn(Modifier.fillMaxSize().testTag("log-list"), state = listState, contentPadding = navBarContentPadding()) {
            itemsIndexed(ui.commits, key = { _, c -> c.hash }) { index, commit ->
                CommitRow(commit, first = index == 0, last = index == ui.commits.lastIndex && !ui.more, onClick = { onOpen(commit) })
            }
            if (ui.more || ui.error != null) {
                item(key = "tail") { LogTail(ui.error != null, vm::loadMore) }
            }
        }
    }
}

@Composable
private fun LogTail(failed: Boolean, onRetry: () -> Unit) {
    Box(Modifier.fillMaxWidth().padding(16.dp), contentAlignment = Alignment.Center) {
        if (failed) {
            Text(
                stringResource(R.string.v_retry),
                style = Orrery.type.titleSmall.copy(color = Orrery.colors.accentInk),
                modifier = Modifier.clickable(onClick = onRetry).padding(8.dp).testTag("log-retry"),
            )
        } else {
            LoadingState(Modifier.height(48.dp), rows = 1)
        }
    }
}

@Composable
fun CommitRow(commit: LogCommit, first: Boolean, last: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Row(modifier.fillMaxWidth().height(IntrinsicSize.Min).clickable(onClick = onClick).testTag("commit-${commit.hash}")) {
        CommitGraph(first, last, commit.merge, Modifier.width(36.dp).fillMaxHeight())
        Column(Modifier.weight(1f).padding(top = 10.dp, bottom = 10.dp, end = 12.dp)) {
            Text(commit.subject, style = Orrery.type.titleSmall.copy(fontWeight = FontWeight.Medium), maxLines = 2, overflow = TextOverflow.Ellipsis)
            val decorations = commit.decorations
            if (decorations.isNotEmpty()) {
                Row(Modifier.padding(top = 4.dp), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                    for (label in decorations.take(MAX_CHIPS)) RefChip(label)
                }
            }
            Text(
                "${commit.shortHash}, ${commit.author}, ${ageText(commit.time)}",
                style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
    }
}

@Composable
private fun RefChip(label: String) {
    val colors = Orrery.colors
    val tone: Color = when {
        label.startsWith("HEAD") -> colors.accent
        label.startsWith("tag:") -> colors.waiting
        else -> colors.inkMuted
    }
    Text(
        label.removePrefix("HEAD -> "),
        style = Orrery.type.caption.copy(color = tone, fontWeight = FontWeight.SemiBold),
        maxLines = 1,
        overflow = TextOverflow.Ellipsis,
        modifier = Modifier.clip(RoundedCornerShape(6.dp)).background(tone.copy(alpha = 0.14f)).padding(horizontal = 6.dp, vertical = 1.dp),
    )
}

@Composable
private fun CommitGraph(first: Boolean, last: Boolean, merge: Boolean, modifier: Modifier) {
    val line = Orrery.colors.accent
    val background = Orrery.colors.canvas
    Canvas(modifier) {
        val x = size.width / 2
        val dotY = DOT_Y.dp.toPx()
        val stroke = LINE_WIDTH.dp.toPx()
        if (!first) drawLine(line.copy(alpha = 0.5f), Offset(x, 0f), Offset(x, dotY), stroke)
        if (!last) drawLine(line.copy(alpha = 0.5f), Offset(x, dotY), Offset(x, size.height), stroke)
        if (merge) {
            drawCircle(background, MERGE_RADIUS.dp.toPx(), Offset(x, dotY))
            drawCircle(line, MERGE_RADIUS.dp.toPx(), Offset(x, dotY), style = Stroke(MERGE_STROKE.dp.toPx()))
        } else {
            drawCircle(line, DOT_RADIUS.dp.toPx(), Offset(x, dotY))
        }
    }
}

private const val MAX_CHIPS = 4
private const val DOT_Y = 22f
private const val LINE_WIDTH = 2f
private const val MERGE_RADIUS = 6f
private const val MERGE_STROKE = 2.5f
private const val DOT_RADIUS = 5f

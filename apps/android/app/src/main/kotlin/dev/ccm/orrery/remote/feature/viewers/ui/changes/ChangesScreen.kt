package dev.ccm.orrery.remote.feature.viewers.ui.changes

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckCircleOutline
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.CallSplit
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import dev.ccm.orrery.remote.feature.viewers.domain.ChangesStatus
import dev.ccm.orrery.remote.feature.viewers.ui.AsyncPanel
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewFooter
import dev.ccm.orrery.remote.feature.viewers.ui.diff.ReviewViewModel

@Composable
fun ChangesScreen(
    vm: ChangesViewModel,
    review: ReviewViewModel,
    onBack: () -> Unit,
    onOpenDiff: (paths: List<String>, index: Int) -> Unit,
    onOpenChat: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by vm.state.collectAsStateWithLifecycle()
    val draft by review.draft.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = stringResource(R.string.v_changes), onBack = onBack, backDescription = stringResource(R.string.back))
            Box(Modifier.weight(1f).fillMaxWidth()) {
                AsyncPanel(state, onRetry = vm::reload) { status ->
                    PullToRefreshBox(isRefreshing = state.loading && state.has, onRefresh = vm::reload, modifier = Modifier.fillMaxSize()) {
                        ChangesBody(status, draft.reviewed) { entry ->
                            val order = diffOrder(status)
                            onOpenDiff(order.map { it.path }, order.indexOfFirst { it.path == entry.path }.coerceAtLeast(0))
                        }
                    }
                }
            }
            ReviewFooter(review, snack, onOpenChat)
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun ChangesBody(status: ChangesStatus, reviewed: Set<String>, onOpen: (ChangeEntry) -> Unit) {
    val staged = status.staged
    val unstaged = status.unstaged
    LazyColumn(
        modifier = Modifier.fillMaxSize().testTag("changes-list"),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(key = "branch") { BranchRow(status) }
        if (staged.isEmpty() && unstaged.isEmpty()) {
            item(key = "clean") {
                EmptyState(
                    modifier = Modifier.fillParentMaxWidth().height(280.dp),
                    title = stringResource(R.string.v_changes_clean),
                    art = { Icon(Icons.Outlined.CheckCircleOutline, contentDescription = null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
                )
            }
        }
        if (staged.isNotEmpty()) {
            item(key = "staged-head") { SectionTitle(stringResource(R.string.v_staged, staged.size)) }
            items(staged, key = { "s:${it.path}" }) { entry -> FileRow(entry, entry.path in reviewed, { onOpen(entry) }) }
        }
        if (unstaged.isNotEmpty()) {
            item(key = "unstaged-head") { SectionTitle(stringResource(R.string.v_unstaged, unstaged.size)) }
            items(unstaged, key = { "u:${it.path}" }) { entry -> FileRow(entry, entry.path in reviewed, { onOpen(entry) }) }
        }
        if (status.truncated) {
            item(key = "truncated") { Text(stringResource(R.string.v_list_truncated), style = Orrery.type.caption, modifier = Modifier.padding(vertical = 8.dp)) }
        }
    }
}

@Composable
private fun BranchRow(status: ChangesStatus) {
    Row(Modifier.fillMaxWidth().padding(top = 4.dp, bottom = 4.dp).testTag("changes-branch"), verticalAlignment = Alignment.CenterVertically) {
        Icon(Icons.Rounded.CallSplit, contentDescription = null, tint = Orrery.colors.accent, modifier = Modifier.size(18.dp))
        Text(
            text = status.branch ?: stringResource(R.string.v_detached_head),
            style = Orrery.type.titleSmall,
            maxLines = 1,
            modifier = Modifier.weight(1f, fill = false).padding(start = 6.dp),
        )
        if (status.ahead > 0 || status.behind > 0) {
            Icon(Icons.Rounded.ArrowUpward, contentDescription = null, tint = Orrery.colors.inkMuted, modifier = Modifier.padding(start = 8.dp).size(14.dp))
            Text("${status.ahead}", style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
            Icon(Icons.Rounded.ArrowDownward, contentDescription = null, tint = Orrery.colors.inkMuted, modifier = Modifier.padding(start = 6.dp).size(14.dp))
            Text("${status.behind}", style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted))
        }
    }
}

@Composable
private fun SectionTitle(text: String) {
    Text(text, style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted, fontWeight = FontWeight.Bold), modifier = Modifier.padding(top = 8.dp))
}

@Composable
private fun FileRow(entry: ChangeEntry, reviewed: Boolean, onClick: () -> Unit) {
    val slash = entry.path.lastIndexOf('/')
    val name = entry.path.substring(slash + 1)
    val dir = if (slash > 0) entry.path.substring(0, slash) else null
    val tone = markColor(entry.mark)
    ListRow(
        title = name,
        subtitle = dir,
        leading = {
            Box(Modifier.size(22.dp).clip(RoundedCornerShape(6.dp)).background(tone.copy(alpha = 0.16f)), contentAlignment = Alignment.Center) {
                Text(entry.mark, style = Orrery.type.caption.copy(color = tone, fontWeight = FontWeight.ExtraBold))
            }
        },
        trailing = {
            Row(verticalAlignment = Alignment.CenterVertically) {
                val added = entry.added
                val removed = entry.removed
                if (added != null && removed != null && !entry.binary) {
                    Text("+$added", style = Orrery.type.caption.copy(color = Orrery.colors.diffAdd))
                    Text("-$removed", style = Orrery.type.caption.copy(color = Orrery.colors.diffDel), modifier = Modifier.padding(start = 6.dp))
                }
                if (reviewed) {
                    Icon(
                        Icons.Rounded.CheckCircle,
                        contentDescription = stringResource(R.string.review_seen),
                        tint = Orrery.colors.accent,
                        modifier = Modifier.padding(start = 8.dp).size(18.dp).testTag("changes-seen-${entry.path}"),
                    )
                }
            }
        },
        onClick = onClick,
        modifier = Modifier.testTag("changes-row-${entry.path}"),
    )
}

@Composable
private fun markColor(mark: String): Color = when (mark) {
    "A", "?" -> Orrery.colors.done
    "D", "!" -> Orrery.colors.error
    else -> Orrery.colors.waiting
}

package dev.ccm.orrery.remote.feature.pipeline.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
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
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorRetry
import dev.ccm.orrery.remote.core.kit.OrreryProgressBar
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pipeline.domain.PaneRef
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineCard
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineColumn
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineData

private val WIDE_BOARD = 720.dp

data class BoardActions(
    val onOpen: (PipelineCard) -> Unit,
    val onMerge: (PipelineCard) -> Unit,
)

@Composable
fun PipelineScreen(
    vm: PipelineViewModel,
    onBack: () -> Unit,
    onOpenPane: (PaneRef, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    val actions = remember(vm, onOpenPane) { BoardActions({ card -> vm.open(card, onOpenPane) }, vm::merge) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = stringResource(R.string.pip_title), onBack = onBack, backDescription = stringResource(R.string.back))
            PipelineBodyView(ui, vm::refresh, vm::load, actions, Modifier.weight(1f))
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun PipelineBodyView(ui: PipelineUi, onRefresh: () -> Unit, onRetry: () -> Unit, actions: BoardActions, modifier: Modifier = Modifier) {
    PullToRefreshBox(isRefreshing = ui.refreshing, onRefresh = onRefresh, modifier = modifier) {
        when (val body = ui.body) {
            PipelineBody.Loading -> PipelineSkeleton(Modifier.verticalScroll(rememberScrollState()).padding(16.dp))
            is PipelineBody.Error -> Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp)) {
                ErrorRetry(body.message.asString(), onRetry, Modifier.testTag("pipeline-error"))
            }
            is PipelineBody.Content -> PipelineContent(body.data, ui, actions)
        }
    }
}

@Composable
fun PipelineSkeleton(modifier: Modifier = Modifier) {
    ShimmerHost(modifier.fillMaxWidth().testTag("pipeline-skeleton")) {
        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            repeat(4) { SkeletonBlock(Modifier.fillMaxWidth(), height = 76.dp, radius = 14.dp) }
        }
    }
}

@Composable
private fun PipelineContent(data: PipelineData, ui: PipelineUi, actions: BoardActions) {
    val cards = remember(data) { data.cards }
    if (cards.isEmpty()) {
        EmptyState(title = stringResource(R.string.pip_empty), modifier = Modifier.testTag("pipeline-empty"))
        return
    }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        if (maxWidth >= WIDE_BOARD) {
            Column(Modifier.fillMaxSize().padding(16.dp)) {
                if (data.total > 0) PipelineSummary(data.done, data.total)
                Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    for (column in PipelineColumn.entries) {
                        BoardColumn(column, cards.filter { it.column == column }, ui, actions, Modifier.weight(1f))
                    }
                }
            }
        } else {
            LazyColumn(contentPadding = navBarContentPadding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.fillMaxSize()) {
                if (data.total > 0) item(key = "summary") { PipelineSummary(data.done, data.total) }
                for (column in PipelineColumn.entries) {
                    val inColumn = cards.filter { it.column == column }
                    if (inColumn.isEmpty()) continue
                    item(key = "label-$column") { SectionLabel(columnLabel(column), count = inColumn.size) }
                    items(inColumn, key = { it.id }) { card -> BoardCard(card, ui, actions) }
                }
            }
        }
    }
}

@Composable
private fun BoardColumn(column: PipelineColumn, cards: List<PipelineCard>, ui: PipelineUi, actions: BoardActions, modifier: Modifier) {
    LazyColumn(modifier.testTag("pipeline-column-$column"), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        item(key = "label") { SectionLabel(columnLabel(column), count = cards.size) }
        items(cards, key = { it.id }) { card -> BoardCard(card, ui, actions) }
    }
}

@Composable
private fun BoardCard(card: PipelineCard, ui: PipelineUi, actions: BoardActions) {
    PipelineCardView(
        card = card,
        canMerge = ui.full,
        merging = card.id in ui.merging,
        onOpen = if (card.pane == null) null else ({ actions.onOpen(card) }),
        onMerge = { actions.onMerge(card) },
    )
}

@Composable
fun PipelineSummary(done: Int, total: Int, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().padding(bottom = 8.dp)) {
        Text(stringResource(R.string.pip_phases_done, done, total), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted), modifier = Modifier.testTag("pipeline-summary"))
        OrreryProgressBar(fraction = if (total == 0) 0f else done.toFloat() / total, color = Orrery.colors.done, modifier = Modifier.padding(top = 6.dp), height = 6.dp)
    }
}

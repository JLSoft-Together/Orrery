package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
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
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import androidx.compose.material3.Text

@Composable
fun MachineStateScreen(
    vm: MachineStateViewModel,
    onBack: () -> Unit,
    onPipeline: (String) -> Unit,
    modifier: Modifier = Modifier,
    nowClock: () -> Long = System::currentTimeMillis,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.toasts, snack)
    val now by rememberNowMillis(true, nowClock)
    val actions = remember(vm, onPipeline) { StateActions(vm::retry, vm::handoff, onPipeline) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(title = stringResource(R.string.ms_title), onBack = onBack, backDescription = stringResource(R.string.back))
            MachineStatesBody(ui, now, actions, vm::refresh, Modifier.weight(1f))
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
        ui.pick?.let { pick -> HandoffPicker(pick, onPick = vm::pickPane, onDismiss = vm::dismissPick) }
    }
}

private val MIN_CARD_WIDTH = 340.dp

@Composable
fun MachineStatesBody(ui: MachineStatesUi, nowMillis: Long, actions: StateActions, onRefresh: () -> Unit, modifier: Modifier = Modifier) {
    if (ui.cards.isEmpty()) {
        EmptyState(title = stringResource(R.string.ms_no_machines), modifier = modifier.testTag("state-empty"))
        return
    }
    PullToRefreshBox(isRefreshing = ui.refreshing, onRefresh = onRefresh, modifier = modifier) {
        LazyVerticalGrid(
            columns = GridCells.Adaptive(MIN_CARD_WIDTH),
            contentPadding = navBarContentPadding(16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
            modifier = Modifier.fillMaxSize().testTag("state-list"),
        ) {
            items(ui.cards, key = { it.id }) { card -> MachineStateCard(card, nowMillis, actions) }
        }
    }
}

@Composable
fun HandoffPicker(pick: HandoffPick, onPick: (String) -> Unit, onDismiss: () -> Unit) {
    OrreryBottomSheet(onDismiss = onDismiss) {
        Column(Modifier.padding(bottom = 8.dp)) {
            Text(
                stringResource(R.string.ms_pick_pane),
                style = Orrery.type.title,
                modifier = Modifier.padding(start = 20.dp, top = 16.dp, end = 20.dp, bottom = 8.dp),
            )
            for (target in pick.targets) {
                ListRow(
                    title = target.title,
                    leading = { Icon(Icons.Outlined.Terminal, contentDescription = null, tint = Orrery.colors.inkMuted) },
                    onClick = { onPick(target.paneKey) },
                    modifier = Modifier.testTag("handoff-pane-${target.paneKey}"),
                )
            }
        }
    }
}

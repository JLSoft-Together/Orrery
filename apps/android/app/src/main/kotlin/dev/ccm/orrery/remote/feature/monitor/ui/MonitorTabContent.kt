package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import kotlinx.coroutines.flow.SharedFlow

const val SINCE_TICK_MS = 20_000L

@Composable
fun rememberOutcomeToasts(messages: SharedFlow<RenameOutcome>): SnackbarHostState {
    val host = remember { SnackbarHostState() }
    val needFull = stringResource(R.string.role_need_full)
    val denied = stringResource(R.string.err_role_denied)
    val failed = stringResource(R.string.kit_error_title)
    LaunchedEffect(messages) {
        messages.collect { outcome ->
            val text = when (outcome) {
                RenameOutcome.NeedFull -> needFull
                RenameOutcome.Denied -> denied
                RenameOutcome.Failed -> failed
                RenameOutcome.Done -> null
            }
            if (text != null) host.showSnackbar(text)
        }
    }
    return host
}

@Composable
fun MonitorTabContent(
    viewModel: MonitorViewModel,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
    topBar: Boolean = true,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val now by rememberNowMillis(SINCE_TICK_MS)
    val snackbar = rememberOutcomeToasts(viewModel.messages)
    val actions = remember(viewModel, onOpenDetail) {
        MonitorActions(
            onSelect = viewModel::select,
            onToggleMode = viewModel::toggleMode,
            onOpenDetail = { onOpenDetail(it.terminalId) },
            onAskRename = viewModel::askRename,
            onRetry = viewModel::retry,
            onSubmitRename = viewModel::submitRename,
            onDismissRename = viewModel::dismissRename,
            onAdopt = viewModel::openAdopt,
        )
    }
    MonitorScreen(state, now, actions, modifier, snackbar, topBar)
    val adopt by viewModel.adopt.collectAsStateWithLifecycle()
    AdoptSheetHost(adopt, viewModel.adoptActions)
}

@Composable
fun SessionDetailContent(
    viewModel: SessionDetailViewModel,
    onBack: () -> Unit,
    onOpenTerminal: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val snackbar = rememberOutcomeToasts(viewModel.messages)
    SessionDetailScreen(
        state = state,
        onBack = onBack,
        onOpenTerminal = onOpenTerminal,
        onAskRename = viewModel::askRename,
        onSubmitRename = viewModel::submitRename,
        onDismissRename = viewModel::dismissRename,
        modifier = modifier,
        snackbar = snackbar,
        onAdopt = viewModel::openAdopt,
    )
    val adopt by viewModel.adopt.collectAsStateWithLifecycle()
    AdoptSheetHost(adopt, viewModel.adoptActions)
}

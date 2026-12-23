package dev.ccm.orrery.remote.feature.monitor.ui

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
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.Terminal
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.LoadingState
import dev.ccm.orrery.remote.core.kit.NameDialog
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.monitor.domain.MAX_SESSION_ALIAS

@Composable
fun SessionDetailScreen(
    state: SessionDetailState,
    onBack: () -> Unit,
    onOpenTerminal: (String) -> Unit,
    onAskRename: () -> Unit,
    onSubmitRename: (String) -> Unit,
    onDismissRename: () -> Unit,
    modifier: Modifier = Modifier,
    snackbar: SnackbarHostState? = null,
    onAdopt: () -> Unit = {},
) {
    val session = state.session
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = session?.title.orEmpty(),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    if (session != null) {
                        OrreryIconButton(
                            icon = Icons.Rounded.Edit,
                            contentDescription = stringResource(R.string.rename_session),
                            onClick = onAskRename,
                            modifier = Modifier.testTag("mon-rename-session"),
                        )
                    }
                },
            )
            when {
                session != null -> {
                    LazyColumn(
                        modifier = Modifier.weight(1f).fillMaxWidth(),
                        contentPadding = PaddingValues(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 16.dp),
                    ) {
                        item { SessionHead(session, state.project, state.machineName) }
                        item { SessionFacts(session, Modifier.padding(top = 12.dp)) }
                        item { SectionLabel(stringResource(R.string.detail_subagents), count = session.subagents.size) }
                        item { SessionSubagents(session) }
                        item { SectionLabel(stringResource(R.string.act_title)) }
                        item { SessionActivity(state.activity) }
                    }
                    Column(
                        modifier = Modifier.navigationBarsPadding().padding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        if (state.adoptable) AdoptButton(session.terminalId, onAdopt)
                        OrreryButton(
                            label = stringResource(R.string.detail_open_terminal),
                            onClick = { onOpenTerminal(session.terminalId) },
                            icon = Icons.Rounded.Terminal,
                            modifier = Modifier.testTag("detail-open-terminal"),
                        )
                    }
                }
                state.loading -> LoadingState(Modifier.weight(1f))
                else -> EmptyState(title = stringResource(R.string.v_monitor_empty), modifier = Modifier.weight(1f))
            }
        }
        if (snackbar != null) OrreryToastHost(snackbar, Modifier.align(Alignment.BottomCenter).padding(16.dp))
    }
    val renaming = state.renaming
    if (renaming != null) {
        NameDialog(
            title = stringResource(R.string.rename_session),
            initial = renaming.alias.orEmpty(),
            maxLength = MAX_SESSION_ALIAS,
            hint = stringResource(R.string.rename_session_hint),
            onSubmit = onSubmitRename,
            onDismiss = onDismissRename,
        )
    }
}

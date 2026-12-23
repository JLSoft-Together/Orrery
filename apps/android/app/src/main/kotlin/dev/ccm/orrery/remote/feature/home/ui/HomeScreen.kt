package dev.ccm.orrery.remote.feature.home.ui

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
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.NameDialog
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.domain.HomeModel
import dev.ccm.orrery.remote.feature.home.domain.HomePhase
import dev.ccm.orrery.remote.feature.home.domain.MenuAction
import dev.ccm.orrery.remote.feature.home.domain.retryable
import dev.ccm.orrery.remote.remote.machines.MAX_MACHINE_ALIAS

class HomeActions(
    val onOpen: (String) -> Unit,
    val onPair: () -> Unit,
    val onStates: () -> Unit,
    val onOpenInbox: () -> Unit,
    val onRetryNow: (String) -> Unit,
    val onReconnect: (String) -> Unit,
    val onRename: (String, String) -> Unit,
    val onForget: (String) -> Unit,
    val onCleanDuplicates: (List<String>) -> Unit,
    val onTerminalSpike: (() -> Unit)? = null,
    val onPaste: (() -> Unit)? = null,
)

@Composable
fun HomeScreen(state: HomeUiState, actions: HomeActions, nowMillis: () -> Long, modifier: Modifier = Modifier, banner: @Composable () -> Unit = {}) {
    val toast = remember { SnackbarHostState() }
    var debugOpen by rememberSaveable { mutableStateOf(false) }
    val cleanedMessage = stringResource(R.string.clean_old_done)
    var cleaned by remember { mutableStateOf(0) }
    LaunchedEffect(cleaned) { if (cleaned > 0) toast.showSnackbar(cleanedMessage) }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = stringResource(R.string.home_title),
                actions = {
                    if (actions.onTerminalSpike != null) {
                        OrreryIconButton(Icons.Rounded.Tune, stringResource(R.string.home_debug_menu), { debugOpen = true }, Modifier.testTag("debug-menu"))
                    }
                },
            )
            when (state) {
                HomeUiState.Loading -> SkeletonRows(Modifier.fillMaxSize(), count = 3, rowHeight = SKELETON_CARD_HEIGHT)
                is HomeUiState.Loaded -> if (state.model.empty) {
                    EmptyMachines(actions.onPair, actions.onPaste)
                } else {
                    HomeList(state.model, actions, nowMillis, onCleaned = { cleaned += 1 }, banner = banner)
                }
            }
        }
        OrreryToastHost(toast, Modifier.align(Alignment.BottomCenter).navigationBarsPadding())
    }
    if (debugOpen && actions.onTerminalSpike != null) {
        DebugMenuSheet(onTerminalSpike = { debugOpen = false; actions.onTerminalSpike.invoke() }, onDismiss = { debugOpen = false })
    }
}

private val SKELETON_CARD_HEIGHT = 84.dp

@Composable
private fun HomeList(model: HomeModel, actions: HomeActions, nowMillis: () -> Long, onCleaned: () -> Unit, banner: @Composable () -> Unit) {
    val ticking = model.cards.any { it.showsBanner }
    val now by rememberNowMillis(ticking, nowMillis)
    var menuId by rememberSaveable { mutableStateOf<String?>(null) }
    var renameId by rememberSaveable { mutableStateOf<String?>(null) }
    var forgetId by rememberSaveable { mutableStateOf<String?>(null) }
    var cleanOpen by rememberSaveable { mutableStateOf(false) }
    Column(Modifier.fillMaxSize()) {
        Box(Modifier.padding(horizontal = Orrery.shape.pad)) { banner() }
        LazyColumn(
            modifier = Modifier.weight(1f).fillMaxWidth().testTag("home-list"),
            contentPadding = PaddingValues(horizontal = Orrery.shape.pad),
            verticalArrangement = Arrangement.spacedBy(Orrery.shape.gap),
        ) {
            item(key = "waiting") { AllWaitingStrip(model.allWaiting, actions.onOpenInbox) }
            if (model.phase != HomePhase.Connected) {
                item(key = "offline") {
                    OfflineNotice(
                        enabled = model.phase == HomePhase.Offline,
                        onRetry = { model.cards.filter { it.retryable() }.forEach { actions.onRetryNow(it.id) } },
                    )
                }
            }
            item(key = "connected") { SectionLabel(stringResource(model.phase.sectionRes()), count = model.cards.size) }
            items(model.cards, key = { it.id }) { card ->
                MachineCard(
                    card = card,
                    nowMillis = now,
                    onOpen = { actions.onOpen(card.id) },
                    onMenu = { menuId = card.id },
                    onRename = { renameId = card.id },
                    onRetryNow = { actions.onRetryNow(card.id) },
                )
            }
            if (model.duplicates.isNotEmpty()) {
                item(key = "dup-label") { SectionLabel(stringResource(R.string.home_duplicates), count = model.duplicates.size) }
                item(key = "dup") { DuplicatesCard(model.duplicates, onClean = { cleanOpen = true }) }
            }
            item(key = "states") { StatesTile(actions.onStates) }
        }
        OrreryButton(
            label = stringResource(R.string.pair_machine),
            onClick = actions.onPair,
            icon = Icons.Rounded.Add,
            modifier = Modifier.padding(Orrery.shape.pad).navigationBarsPadding().testTag("pair-fab"),
        )
    }
    val menuCard = model.cards.firstOrNull { it.id == menuId }
    if (menuCard != null) {
        MachineMenuSheet(
            card = menuCard,
            onDismiss = { menuId = null },
            onAction = { action ->
                menuId = null
                when (action) {
                    MenuAction.Rename -> renameId = menuCard.id
                    MenuAction.Reconnect -> actions.onReconnect(menuCard.id)
                    MenuAction.Forget -> forgetId = menuCard.id
                }
            },
        )
    }
    val renameCard = model.cards.firstOrNull { it.id == renameId }
    if (renameCard != null) {
        NameDialog(
            title = stringResource(R.string.rename_machine),
            initial = renameCard.alias.orEmpty(),
            maxLength = MAX_MACHINE_ALIAS,
            hint = stringResource(R.string.rename_machine_hint),
            onSubmit = { actions.onRename(renameCard.id, it); renameId = null },
            onDismiss = { renameId = null },
        )
    }
    val forgetCard = model.cards.firstOrNull { it.id == forgetId }
    if (forgetCard != null) {
        ConfirmDialog(
            title = stringResource(R.string.forget_title, forgetCard.title),
            body = stringResource(R.string.forget_body),
            confirmLabel = stringResource(R.string.forget),
            cancelLabel = stringResource(R.string.cancel),
            danger = true,
            onConfirm = { actions.onForget(forgetCard.id); forgetId = null },
            onDismiss = { forgetId = null },
        )
    }
    if (cleanOpen) {
        ConfirmDialog(
            title = stringResource(R.string.clean_old_title),
            body = stringResource(R.string.clean_old_body, model.duplicates.size),
            confirmLabel = stringResource(R.string.forget),
            cancelLabel = stringResource(R.string.cancel),
            danger = true,
            onConfirm = {
                actions.onCleanDuplicates(model.duplicates.map { it.id })
                cleanOpen = false
                onCleaned()
            },
            onDismiss = { cleanOpen = false },
        )
    }
}

package dev.ccm.orrery.remote.feature.inbox.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.inbox.api.AllInboxRoute
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxViewModel
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute

fun inboxRoute(target: InboxTarget): NavKey =
    if (target.chat) ChatRoute(target.machineId, target.paneKey) else TerminalRoute(target.machineId, target.paneKey, target.sessionId)

fun EntryProviderScope<NavKey>.inboxEntries(graph: AppGraph, navigator: Navigator) {
    entry<AllInboxRoute> {
        val vm: AllInboxViewModel = viewModel(
            factory = viewModelFactory { initializer { AllInboxViewModel(graph.inbox.source, graph.appScope) } },
        )
        AllInboxScreen(vm, graph.clock::nowMillis, onBack = navigator::back, onOpen = { navigator.go(inboxRoute(it)) })
    }
}

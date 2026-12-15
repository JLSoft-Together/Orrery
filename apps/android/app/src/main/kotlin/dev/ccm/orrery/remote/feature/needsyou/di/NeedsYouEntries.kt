package dev.ccm.orrery.remote.feature.needsyou.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.machineHomeRoute
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.inbox.api.AllInboxRoute
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.api.inboxRoute
import dev.ccm.orrery.remote.feature.needsyou.api.NeedsYouRoute
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsActions
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsYouScreen
import dev.ccm.orrery.remote.feature.needsyou.ui.NeedsYouViewModel
import kotlinx.coroutines.launch

fun EntryProviderScope<NavKey>.needsYouEntries(graph: AppGraph, navigator: Navigator) {
    entry<NeedsYouRoute> {
        val vm: NeedsYouViewModel = viewModel(
            factory = viewModelFactory {
                initializer { NeedsYouViewModel(graph.needsYou.inboxEntry, graph.needsYou.source, graph.needsYou.pushed, graph.clock::nowMillis) }
            },
        )
        val actions = androidx.compose.runtime.remember(vm, navigator) {
            NeedsActions(
                onBack = navigator::back,
                onAllInbox = { navigator.go(AllInboxRoute) },
                onOpenPane = { item -> navigator.go(inboxRoute(InboxTarget(item.machineId, item.paneKey, item.sessionId, item.chat))) },
                onOpenMachine = { id ->
                    graph.appScope.launch { graph.home.switcher.switchTo(id) }
                    navigator.go(machineHomeRoute(id, graph.host.find(id)?.store?.view?.value?.chatEnabled == true))
                },
                onPick = vm::pick,
                onSnooze = vm::snooze,
            )
        }
        NeedsYouScreen(vm, graph.clock::nowMillis, actions)
    }
}

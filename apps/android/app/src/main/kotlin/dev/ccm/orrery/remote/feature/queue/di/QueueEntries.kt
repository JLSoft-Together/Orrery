package dev.ccm.orrery.remote.feature.queue.di

import dev.ccm.orrery.remote.feature.actions.api.DangerController
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.queue.api.QueueRoute
import dev.ccm.orrery.remote.feature.queue.ui.QueueScreen
import dev.ccm.orrery.remote.feature.queue.ui.QueueViewModel
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute

fun EntryProviderScope<NavKey>.queueEntries(graph: AppGraph, navigator: Navigator) {
    entry<QueueRoute> { route ->
        val vm: QueueViewModel = viewModel(
            key = "queue-${route.machineId}",
            factory = viewModelFactory { initializer { QueueViewModel(route.machineId, graph.queue.source, graph.clock, danger = DangerController(graph.dangerAuth)) } },
        )
        QueueScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenPane = { card, chatEnabled ->
                navigator.go(
                    if (card.isAgent && chatEnabled) {
                        ChatRoute(route.machineId, card.key)
                    } else {
                        TerminalRoute(route.machineId, card.key, card.sessionId)
                    },
                )
            },
            nowClock = graph.clock::nowMillis,
        )
    }
}

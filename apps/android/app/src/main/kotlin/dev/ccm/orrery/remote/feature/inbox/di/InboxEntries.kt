package dev.ccm.orrery.remote.feature.inbox.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.inbox.api.AllInboxRoute
import dev.ccm.orrery.remote.feature.inbox.api.inboxRoute
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.AllInboxViewModel

fun EntryProviderScope<NavKey>.inboxEntries(graph: AppGraph, navigator: Navigator) {
    entry<AllInboxRoute> {
        val vm: AllInboxViewModel = viewModel(
            factory = viewModelFactory { initializer { AllInboxViewModel(graph.inbox.source, graph.appScope) } },
        )
        AllInboxScreen(vm, graph.clock::nowMillis, onBack = navigator::back, onOpen = { navigator.go(inboxRoute(it)) })
    }
}

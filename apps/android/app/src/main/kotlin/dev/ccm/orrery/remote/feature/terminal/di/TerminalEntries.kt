package dev.ccm.orrery.remote.feature.terminal.di

import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSpikeRoute
import dev.ccm.orrery.remote.feature.terminal.data.FixtureSource
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalSpikeScreen
import dev.ccm.orrery.remote.feature.terminal.ui.TerminalSpikeViewModel

fun EntryProviderScope<NavKey>.terminalEntries() {
    entry<TerminalSpikeRoute> {
        val app = LocalContext.current.applicationContext
        val vm: TerminalSpikeViewModel = viewModel(factory = viewModelFactory { initializer { TerminalSpikeViewModel(FixtureSource(app)::load) } })
        TerminalSpikeScreen(vm)
    }
}

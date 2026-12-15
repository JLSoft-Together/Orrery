package dev.ccm.orrery.remote.feature.inbox.di

import androidx.compose.runtime.Composable
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.feature.inbox.api.InboxEntry
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.data.InboxSource
import dev.ccm.orrery.remote.feature.inbox.data.RemoteInboxSource
import dev.ccm.orrery.remote.feature.inbox.ui.InboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.InboxViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class InboxModule(host: RemoteHost, machines: MachineRepository, private val nowMillis: () -> Long) : InboxEntry {
    val source: InboxSource = RemoteInboxSource(host, machines)

    val clock: () -> Long get() = nowMillis

    @Composable
    override fun Machine(machineId: String, onOpen: (InboxTarget) -> Unit, actions: @Composable () -> Unit) {
        val vm: InboxViewModel = viewModel(
            key = "inbox-$machineId",
            factory = viewModelFactory { initializer { InboxViewModel(machineId, source) } },
        )
        InboxScreen(machineId, vm, nowMillis, onOpen, actions)
    }
}

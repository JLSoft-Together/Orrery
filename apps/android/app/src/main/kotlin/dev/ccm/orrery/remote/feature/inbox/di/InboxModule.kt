package dev.ccm.orrery.remote.feature.inbox.di

import androidx.compose.runtime.Composable
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.feature.inbox.api.InboxEntry
import dev.ccm.orrery.remote.feature.inbox.api.InboxTarget
import dev.ccm.orrery.remote.feature.inbox.api.MachineLive
import dev.ccm.orrery.remote.feature.inbox.api.NeedsChoice
import dev.ccm.orrery.remote.feature.inbox.api.NeedsItem
import dev.ccm.orrery.remote.feature.inbox.domain.AllInboxRow
import dev.ccm.orrery.remote.feature.inbox.domain.mergeInbox
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map
import dev.ccm.orrery.remote.feature.inbox.data.InboxSource
import dev.ccm.orrery.remote.feature.inbox.data.RemoteInboxSource
import dev.ccm.orrery.remote.feature.inbox.ui.InboxScreen
import dev.ccm.orrery.remote.feature.inbox.ui.InboxViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository

class InboxModule(host: RemoteHost, machines: MachineRepository, private val nowMillis: () -> Long) : InboxEntry {
    val source: InboxSource = RemoteInboxSource(host, machines)

    val clock: () -> Long get() = nowMillis

    override fun machines(): Flow<List<MachineLive>> = source.all().map { list -> list.map { MachineLive(it.id, it.name, it.live) } }

    override fun needs(): Flow<List<NeedsItem>> = source.all().map { machines ->
        mergeInbox(machines).rows.filter { it.needsUser }.map { it.toNeeds() }
    }

    @Composable
    override fun Machine(machineId: String, onOpen: (InboxTarget) -> Unit, actions: @Composable () -> Unit) {
        val vm: InboxViewModel = viewModel(
            key = "inbox-$machineId",
            factory = viewModelFactory { initializer { InboxViewModel(machineId, source) } },
        )
        InboxScreen(machineId, vm, nowMillis, onOpen, actions)
    }
}

private fun AllInboxRow.toNeeds(): NeedsItem {
    val pane = row.pane
    val question = pane.menu?.question?.takeIf { it.isNotEmpty() } ?: pane.question ?: row.text ?: pane.waitText
    return NeedsItem(
        key = key,
        machineId = machineId,
        machineName = machineName,
        paneKey = pane.key,
        sessionId = pane.sessionId,
        chat = pane.isAgent && chatEnabled,
        agent = pane.agent,
        rail = pane.rail,
        title = pane.title,
        tab = row.tab.displayName,
        reason = row.reason,
        text = question,
        sinceMillis = row.sinceMillis ?: pane.menu?.sinceMillis,
        live = live,
        sig = pane.menu?.sig,
        choices = inlineChoices.map { NeedsChoice(it.index, it.label) },
        canSnooze = live && canSnooze && pane.isAsked,
        file = pane.file,
        peer = pane.peer,
    )
}

package dev.ccm.orrery.remote.feature.queue.di

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.feature.queue.api.QueueEntry
import dev.ccm.orrery.remote.feature.queue.data.QueueSource
import dev.ccm.orrery.remote.feature.queue.data.RemoteQueueSource
import dev.ccm.orrery.remote.feature.queue.domain.QueueNudgeCounts
import dev.ccm.orrery.remote.feature.queue.domain.parseQueueWorkspace
import dev.ccm.orrery.remote.feature.queue.domain.queueCount
import dev.ccm.orrery.remote.feature.queue.domain.queueNudgeCounts
import dev.ccm.orrery.remote.feature.queue.ui.QueueNudgePill
import dev.ccm.orrery.remote.feature.queue.ui.QueueOpenButton
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

class QueueModule(host: RemoteHost, machines: MachineRepository) : QueueEntry {
    val source: QueueSource = RemoteQueueSource(host, machines)

    override fun count(machineId: String): Flow<Int> =
        source.feed(machineId).map { queueCount(parseQueueWorkspace(it.view.workspace)) }.distinctUntilChanged()

    @Composable
    override fun OpenButton(machineId: String, onOpen: () -> Unit, modifier: Modifier) {
        val count by remember(machineId) { count(machineId) }.collectAsStateWithLifecycle(0)
        QueueOpenButton(count, onOpen, modifier)
    }

    @Composable
    override fun Nudge(machineId: String, paneKey: String, onOpen: () -> Unit, modifier: Modifier) {
        val counts by remember(machineId, paneKey) {
            source.feed(machineId).map { queueNudgeCounts(parseQueueWorkspace(it.view.workspace), paneKey) }.distinctUntilChanged()
        }.collectAsStateWithLifecycle(QueueNudgeCounts(0, false))
        QueueNudgePill(counts.others, counts.visible, onOpen, modifier)
    }
}

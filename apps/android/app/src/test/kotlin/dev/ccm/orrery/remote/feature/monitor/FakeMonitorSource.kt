package dev.ccm.orrery.remote.feature.monitor

import dev.ccm.orrery.remote.feature.monitor.domain.MonitorInput
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

class FakeMonitorSource(override val machineName: String = "Desk") : MonitorSource {
    val inputs = MutableStateFlow(MonitorInput())
    val roles = MutableStateFlow(DeviceRole.Full)
    val renames = mutableListOf<Pair<String, String?>>()
    var resyncs = 0
    var renameResult = RenameOutcome.Done

    override val input: Flow<MonitorInput> = inputs
    override val role: StateFlow<DeviceRole> = roles

    override suspend fun resync() {
        resyncs++
    }

    override suspend fun rename(terminalId: String, alias: String?): RenameOutcome {
        renames.add(terminalId to alias)
        return renameResult
    }
}

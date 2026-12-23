package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.store.SizeLimit
import dev.ccm.orrery.remote.remote.store.SnapshotTrim
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.serialization.json.JsonObject

data class MonitorInput(
    val snapshot: JsonObject? = null,
    val limit: SizeLimit? = null,
    val trimmed: SnapshotTrim? = null,
    val link: LinkState = LinkState(),
    val latencyMs: Int? = null,
)

enum class RenameOutcome { Done, NeedFull, Denied, Failed }

interface MonitorSource {
    val machineName: String
    val input: Flow<MonitorInput>
    val role: StateFlow<DeviceRole>
    val adoptCall: AdoptCall

    suspend fun resync()

    suspend fun rename(terminalId: String, alias: String?): RenameOutcome
}

const val MAX_SESSION_ALIAS = 80

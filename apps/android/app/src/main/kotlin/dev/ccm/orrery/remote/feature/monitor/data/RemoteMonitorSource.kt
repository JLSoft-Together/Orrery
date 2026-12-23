package dev.ccm.orrery.remote.feature.monitor.data

import dev.ccm.orrery.remote.feature.monitor.domain.ADOPT_COMMAND
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptCall
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptReply
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorInput
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.feature.monitor.domain.adoptReplyOf
import dev.ccm.orrery.remote.remote.connection.MachineConnection
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.role.isRoleDenied
import dev.ccm.orrery.remote.remote.store.MachineStore
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onStart
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

class RemoteMonitorSource(
    override val machineName: String,
    private val store: MachineStore,
    private val connection: MachineConnection,
) : MonitorSource {
    override val role: StateFlow<DeviceRole> = store.role

    override val input: Flow<MonitorInput> = combine(
        store.view.distinctUntilChanged { a, b -> a.snapshot === b.snapshot && a.limit == b.limit && a.trimmed == b.trimmed },
        connection.states,
        connection.rtt.map<Long, Int?> { it.toInt() }.onStart { emit(null) },
    ) { view, link, latency ->
        MonitorInput(snapshot = view.snapshot, limit = view.limit, trimmed = view.trimmed, link = link, latencyMs = latency)
    }

    override val adoptCall: AdoptCall = AdoptCall { fields, timeout ->
        val session = connection.session ?: return@AdoptCall AdoptReply.Err("offline")
        try {
            adoptReplyOf(session.request(ADOPT_COMMAND, fields, timeout))
        } catch (e: CancellationException) {
            throw e
        } catch (e: RemoteCommandException) {
            AdoptReply.Err(e.code)
        } catch (_: Exception) {
            AdoptReply.Err("internal")
        }
    }

    override suspend fun resync() = store.resync()

    override suspend fun rename(terminalId: String, alias: String?): RenameOutcome {
        if (!role.value.canFull) return RenameOutcome.NeedFull
        val session = connection.session ?: return RenameOutcome.Failed
        return try {
            session.request(
                "terminal.alias",
                JsonObject(mapOf("terminalId" to JsonPrimitive(terminalId), "alias" to (alias?.let { JsonPrimitive(it) } ?: JsonNull))),
            )
            RenameOutcome.Done
        } catch (e: CancellationException) {
            throw e
        } catch (e: RemoteCommandException) {
            if (e.code == "role" || isRoleDenied(e.detail)) RenameOutcome.Denied else RenameOutcome.Failed
        } catch (_: Exception) {
            RenameOutcome.Failed
        }
    }
}

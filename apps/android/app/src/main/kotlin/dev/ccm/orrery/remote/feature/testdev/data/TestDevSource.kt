package dev.ccm.orrery.remote.feature.testdev.data

import dev.ccm.orrery.remote.feature.testdev.domain.TestDevFailure
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevReply
import dev.ccm.orrery.remote.feature.testdev.domain.parseTestDevReply
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.serialization.json.JsonObject

interface TestDevSource {
    suspend fun call(machineId: String, type: String, fields: JsonObject? = null, timeoutMillis: Long? = null): TestDevReply

    fun events(machineId: String): Flow<JsonObject>

    fun view(machineId: String): Flow<MachineView>
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteTestDevSource(private val host: RemoteHost, private val hostCommands: HostCommands = HostCommands(host)) : TestDevSource {
    private fun commands(machineId: String): MachineCommands = hostCommands.of(machineId)

    override suspend fun call(machineId: String, type: String, fields: JsonObject?, timeoutMillis: Long?): TestDevReply =
        when (val result = commands(machineId).run(type, fields, timeoutMillis)) {
            is CommandResult.Ok -> parseTestDevReply(result.reply)
            is CommandResult.Failed -> throw TestDevFailure(result.error.code, result.error.detail)
        }

    override fun events(machineId: String): Flow<JsonObject> =
        host.all.map { it[machineId]?.connection }.distinctUntilChanged().flatMapLatest { it?.events ?: emptyFlow() }

    override fun view(machineId: String): Flow<MachineView> =
        host.all.flatMapLatest { it[machineId]?.store?.view ?: flowOf(MachineView()) }
}

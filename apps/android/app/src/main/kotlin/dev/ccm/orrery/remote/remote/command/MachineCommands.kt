package dev.ccm.orrery.remote.remote.command

import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.isRoleDenied
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.serialization.json.JsonObject

data class CommandError(val code: String, val detail: String?, val failure: ConnFailure?) {
    val roleDenied: Boolean
        get() = isRoleDenied(detail)

    val retryable: Boolean
        get() = failure?.retryable == true
}

sealed interface CommandResult {
    data class Ok(val reply: JsonObject) : CommandResult

    data class Failed(val error: CommandError) : CommandResult
}

fun interface RequestSender {
    suspend fun send(type: String, fields: JsonObject?, timeoutMillis: Long?): JsonObject
}

interface MachineCommands {
    val link: LinkState

    suspend fun run(type: String, fields: JsonObject? = null, timeoutMillis: Long? = null): CommandResult
}

class SessionCommands(
    private val sender: RequestSender,
    private val linkOf: () -> LinkState,
) : MachineCommands {
    override val link: LinkState
        get() = linkOf()

    override suspend fun run(type: String, fields: JsonObject?, timeoutMillis: Long?): CommandResult =
        try {
            CommandResult.Ok(sender.send(type, fields, timeoutMillis))
        } catch (error: CancellationException) {
            throw error
        } catch (error: RemoteCommandException) {
            failed(error.code, error.detail)
        } catch (error: Exception) {
            failed("internal", null)
        }

    private fun failed(code: String, detail: String?): CommandResult.Failed =
        CommandResult.Failed(CommandError(code, detail, connFailure(linkOf(), code)))
}

class HostCommands(private val host: RemoteHost) {
    fun of(machineId: String): MachineCommands = SessionCommands(
        sender = { type, fields, timeout ->
            val session = host.find(machineId)?.connection?.session ?: throw RemoteCommandException("offline")
            session.request(type, fields, timeout)
        },
        linkOf = { host.find(machineId)?.connection?.state ?: LinkState() },
    )
}

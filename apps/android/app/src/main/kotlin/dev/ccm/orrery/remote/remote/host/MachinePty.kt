package dev.ccm.orrery.remote.remote.host

import dev.ccm.orrery.remote.remote.connection.MachineConnection
import kotlinx.coroutines.CoroutineScope

interface MachinePty {
    fun tails(): Map<String, ByteArray>

    suspend fun suspendAll()

    suspend fun resumeAll()

    suspend fun dispose()
}

object NoPty : MachinePty {
    override fun tails(): Map<String, ByteArray> = emptyMap()

    override suspend fun suspendAll() = Unit

    override suspend fun resumeAll() = Unit

    override suspend fun dispose() = Unit
}

typealias PtyFactory = (MachineConnection, CoroutineScope) -> MachinePty

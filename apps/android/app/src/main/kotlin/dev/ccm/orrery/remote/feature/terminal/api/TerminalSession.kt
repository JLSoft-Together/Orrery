package dev.ccm.orrery.remote.feature.terminal.api

import dev.ccm.orrery.remote.feature.terminal.domain.TerminalStatus
import dev.ccm.orrery.remote.feature.terminal.engine.FrozenRow
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalFrame
import kotlinx.coroutines.flow.StateFlow

object TerminalLimits {
    const val MAX_ATTACH = 4
    const val INPUT_COALESCE_MILLIS = 30L
    const val TAIL_BYTES = 64 * 1024
    const val QUEUE_BYTES = 8 * 1024
    const val SCROLLBACK_ROWS = 5000
}

interface TerminalSession {
    val machineId: String
    val paneKey: String
    val frames: StateFlow<TerminalFrame>
    val status: StateFlow<TerminalStatus>

    fun history(from: Int, toExclusive: Int): List<FrozenRow>

    fun tail(): ByteArray = ByteArray(0)

    fun input(bytes: ByteArray, claim: Boolean = false)

    fun sendQueued(): Boolean

    fun dropQueued()

    suspend fun close()
}

fun interface TerminalSessions {
    suspend fun open(machineId: String, sessionId: String, paneKey: String, cols: Int, rows: Int): TerminalSession
}

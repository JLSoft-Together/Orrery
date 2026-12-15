package dev.ccm.orrery.remote.remote.wire

import kotlinx.coroutines.channels.ReceiveChannel

sealed interface WireMessage {
    class Text(val text: String) : WireMessage

    class Binary(val bytes: ByteArray) : WireMessage
}

interface WireSocket {
    val incoming: ReceiveChannel<WireMessage>

    val closeCode: Int?

    fun sendBinary(data: ByteArray)

    fun sendText(text: String)

    suspend fun close(code: Int? = null)
}

fun interface WireConnector {
    suspend fun connect(url: String, timeoutMillis: Long): WireSocket
}

class SocketClosedException(val code: Int?) : Exception("socket closed ${code ?: ""}")

object FrameKind {
    const val JSON = 0
    const val PTY_OUT = 1
    const val PTY_IN = 2
    const val PING = 3
}

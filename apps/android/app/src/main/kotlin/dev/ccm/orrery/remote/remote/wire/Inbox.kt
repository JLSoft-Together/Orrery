package dev.ccm.orrery.remote.remote.wire

import kotlinx.coroutines.TimeoutCancellationException
import kotlinx.coroutines.channels.ClosedReceiveChannelException
import kotlinx.coroutines.withTimeout

class InboxTimeoutException : Exception("inbox timeout")

class Inbox(private val socket: WireSocket) {
    private var done = false

    suspend fun next(timeoutMillis: Long? = null): WireMessage {
        if (done) throw SocketClosedException(socket.closeCode)
        return try {
            if (timeoutMillis == null) socket.incoming.receive() else withTimeout(timeoutMillis) { socket.incoming.receive() }
        } catch (error: TimeoutCancellationException) {
            throw InboxTimeoutException()
        } catch (error: ClosedReceiveChannelException) {
            done = true
            throw SocketClosedException(socket.closeCode)
        }
    }

    suspend fun nextBinary(timeoutMillis: Long? = null): ByteArray {
        val read: suspend () -> ByteArray = {
            var out: ByteArray? = null
            while (out == null) {
                val message = next()
                if (message is WireMessage.Binary) out = message.bytes
            }
            out
        }
        if (timeoutMillis == null) return read()
        return try {
            withTimeout(timeoutMillis) { read() }
        } catch (error: TimeoutCancellationException) {
            throw InboxTimeoutException()
        }
    }
}

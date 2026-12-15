package dev.ccm.orrery.remote.remote.wire

import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.channels.ReceiveChannel
import kotlinx.coroutines.withTimeoutOrNull
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okio.ByteString
import okio.ByteString.Companion.toByteString

class OkHttpWireSocket private constructor() : WireSocket {
    private val channel = Channel<WireMessage>(Channel.UNLIMITED)
    private val opened = CompletableDeferred<Boolean>()
    private lateinit var socket: WebSocket

    @Volatile
    private var code: Int? = null

    override val incoming: ReceiveChannel<WireMessage>
        get() = channel

    override val closeCode: Int?
        get() = code

    private val listener = object : WebSocketListener() {
        override fun onOpen(webSocket: WebSocket, response: Response) {
            opened.complete(true)
        }

        override fun onMessage(webSocket: WebSocket, text: String) {
            channel.trySend(WireMessage.Text(text))
        }

        override fun onMessage(webSocket: WebSocket, bytes: ByteString) {
            channel.trySend(WireMessage.Binary(bytes.toByteArray()))
        }

        override fun onClosing(webSocket: WebSocket, code: Int, reason: String) {
            if (this@OkHttpWireSocket.code == null) this@OkHttpWireSocket.code = code
            webSocket.close(code.takeIf { validCode(it) } ?: NORMAL, null)
            channel.close()
        }

        override fun onClosed(webSocket: WebSocket, code: Int, reason: String) {
            if (this@OkHttpWireSocket.code == null) this@OkHttpWireSocket.code = code
            channel.close()
        }

        override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) {
            opened.complete(false)
            channel.close()
        }
    }

    override fun sendBinary(data: ByteArray) {
        socket.send(data.toByteString())
    }

    override fun sendText(text: String) {
        socket.send(text)
    }

    override suspend fun close(code: Int?) {
        if (this.code == null) this.code = code
        val sent = runCatching { socket.close(code?.takeIf { validCode(it) } ?: NORMAL, null) }.getOrDefault(false)
        if (!sent) socket.cancel()
        channel.close()
    }

    companion object {
        private const val NORMAL = 1000

        private fun validCode(code: Int): Boolean = code == NORMAL || code in 3000..4999

        private val shared: OkHttpClient by lazy {
            OkHttpClient.Builder().pingInterval(0, TimeUnit.MILLISECONDS).retryOnConnectionFailure(false).build()
        }

        fun connector(base: OkHttpClient = shared): WireConnector = WireConnector { url, timeoutMillis ->
            val client = base.newBuilder()
                .connectTimeout(timeoutMillis, TimeUnit.MILLISECONDS)
                .readTimeout(0, TimeUnit.MILLISECONDS)
                .build()
            val wire = OkHttpWireSocket()
            wire.socket = client.newWebSocket(Request.Builder().url(url).build(), wire.listener)
            val ok = withTimeoutOrNull(timeoutMillis) { wire.opened.await() }
            if (ok != true) {
                wire.socket.cancel()
                wire.channel.close()
                throw SocketClosedException(null)
            }
            wire
        }
    }
}

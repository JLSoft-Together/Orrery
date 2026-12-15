package dev.ccm.orrery.remote.feature.apkinstall.data

import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkFailure
import dev.ccm.orrery.remote.feature.apkinstall.domain.relayErrorOf
import dev.ccm.orrery.remote.feature.apkinstall.engine.APK_IDLE_TIMEOUT_MILLIS
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkRelay
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkResponse
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkSource
import java.net.Proxy
import java.util.Base64
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.longOrNull
import okhttp3.Call
import okhttp3.OkHttpClient
import okhttp3.Request

const val APK_CONNECT_TIMEOUT_MILLIS = 5_000L
const val APK_CHUNK_BYTES = 262_144
const val APK_CHUNK_TIMEOUT_MILLIS = 20_000L

class HttpApkSource : ApkSource {
    private val client = OkHttpClient.Builder()
        .connectTimeout(APK_CONNECT_TIMEOUT_MILLIS, TimeUnit.MILLISECONDS)
        .readTimeout(APK_IDLE_TIMEOUT_MILLIS, TimeUnit.MILLISECONDS)
        .followRedirects(false)
        .followSslRedirects(false)
        .proxy(Proxy.NO_PROXY)
        .build()

    @Volatile
    private var call: Call? = null

    override suspend fun open(url: String): ApkResponse = withContext(Dispatchers.IO) {
        val c = client.newCall(Request.Builder().url(url).header("Accept-Encoding", "identity").build())
        call = c
        val response = c.execute()
        val body = response.body
        val length = body.contentLength().takeIf { it >= 0 }
        ApkResponse(response.code, length) { sink ->
            withContext(Dispatchers.IO) {
                body.byteStream().use { input ->
                    val buf = ByteArray(65_536)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        if (!sink(buf.copyOf(n))) break
                    }
                }
                response.close()
            }
        }.also { if (response.code != 200) response.close() }
    }

    override fun close() {
        call?.cancel()
        call = null
    }
}

class RelayApkSource(
    private val connect: suspend () -> Boolean,
    private val chunk: suspend (JsonObject) -> JsonObject,
    private val release: () -> Unit = {},
) : ApkRelay {
    @Volatile
    private var closed = false
    private var released = false

    private suspend fun fetch(ticket: String, offset: Long, size: Long): ByteArray {
        val reply = try {
            chunk(buildJsonObject {
                put("ticket", JsonPrimitive(ticket))
                put("offset", JsonPrimitive(offset))
            })
        } catch (e: RelayCommandFailed) {
            throw ApkFailure(relayErrorOf(e.code))
        }
        val b64 = (reply["b64"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        val at = (reply["offset"] as? JsonPrimitive)?.longOrNull
        val total = (reply["total"] as? JsonPrimitive)?.longOrNull
        if (b64 == null || at != offset) throw ApkFailure(ApkError.Interrupted)
        if (total != size) throw ApkFailure(ApkError.Size)
        val bytes = try {
            Base64.getDecoder().decode(b64)
        } catch (e: IllegalArgumentException) {
            throw ApkFailure(ApkError.Interrupted)
        }
        if (bytes.size > APK_CHUNK_BYTES) throw ApkFailure(ApkError.Interrupted)
        val eof = (reply["eof"] as? JsonPrimitive)?.content == "true"
        if (!eof && bytes.size != APK_CHUNK_BYTES) throw ApkFailure(ApkError.Interrupted)
        return bytes
    }

    override suspend fun open(ticket: String, size: Long): ApkResponse {
        closed = false
        released = false
        if (!connect()) throw ApkFailure(ApkError.Relay)
        val first = fetch(ticket, 0, size)
        return ApkResponse(200, size) { sink ->
            var offset = 0L
            var bytes = first
            while (!closed) {
                if (!sink(bytes)) break
                offset += bytes.size
                if (offset >= size || bytes.size != APK_CHUNK_BYTES) break
                bytes = fetch(ticket, offset, size)
            }
        }
    }

    override fun close() {
        closed = true
        if (released) return
        released = true
        release()
    }
}

class RelayCommandFailed(val code: String) : Exception(code)

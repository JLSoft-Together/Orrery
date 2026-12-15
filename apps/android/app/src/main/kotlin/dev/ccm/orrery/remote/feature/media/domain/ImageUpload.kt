package dev.ccm.orrery.remote.feature.media.domain

import dev.ccm.orrery.remote.remote.role.isRoleDenied
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.cancellation.CancellationException
import kotlin.io.encoding.Base64
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.put

const val CHUNK_BYTES = 384 * 1024
const val PUT_TIMEOUT_MS = 20_000L
const val PUT_CAP = "fsput"

enum class PutError { Denied, Role, Offline, Expired, Order, Busy, TooLarge, Image, Failed }

class PutFailure(val error: PutError) : Exception("PutFailure($error)")

data class PutResult(val path: String, val name: String)

class DeskFailure(val code: String, val detail: String? = null) : Exception("DeskFailure($code)")

class DeskReply(val data: JsonElement? = null, val pending: Boolean = false, val cancelled: Boolean = false) {
    val map: JsonObject
        get() = data as? JsonObject ?: JsonObject(emptyMap())
}

fun interface DeskCall {
    suspend fun call(type: String, fields: JsonObject?, timeoutMillis: Long?): DeskReply
}

fun splitChunks(bytes: ByteArray, size: Int = CHUNK_BYTES): List<ByteArray> {
    if (bytes.isEmpty()) return emptyList()
    val out = ArrayList<ByteArray>((bytes.size + size - 1) / size)
    var at = 0
    while (at < bytes.size) {
        out += bytes.copyOfRange(at, minOf(at + size, bytes.size))
        at += size
    }
    return out
}

private val counter = AtomicInteger()

fun newUploadId(nowMillis: Long = System.currentTimeMillis()): String {
    val next = counter.incrementAndGet() and 0xFFFF
    return "u" + (nowMillis * 1000).toString(36) + next.toString(36)
}

private fun fromCode(code: String): PutError = when (code) {
    "denied" -> PutError.Denied
    "offline", "timeout" -> PutError.Offline
    "expired" -> PutError.Expired
    "order" -> PutError.Order
    "busy", "rate", "limit" -> PutError.Busy
    "size" -> PutError.TooLarge
    "image" -> PutError.Image
    else -> PutError.Failed
}

private fun fromFailure(code: String, detail: String?): PutError = if (isRoleDenied(detail)) PutError.Role else fromCode(code)

private fun JsonObject.flag(key: String): Boolean = (get(key) as? JsonPrimitive)?.booleanOrNull == true

private fun JsonObject.text(key: String): String? = (get(key) as? JsonPrimitive)?.takeIf { it.isString }?.content

suspend fun putImage(call: DeskCall, root: String, bytes: ByteArray, up: String? = null): PutResult {
    if (bytes.isEmpty()) throw PutFailure(PutError.Image)
    if (bytes.size > MAX_IMAGE_BYTES) throw PutFailure(PutError.TooLarge)
    val id = up ?: newUploadId()
    val chunks = splitChunks(bytes)
    try {
        for (seq in chunks.indices) {
            val last = seq == chunks.size - 1
            val fields = buildJsonObject {
                put("root", root)
                put("up", id)
                put("seq", seq)
                put("last", last)
                put("b64", Base64.Default.encode(chunks[seq]))
            }
            val reply = call.call("fs.put", fields, PUT_TIMEOUT_MS)
            if (reply.pending || reply.cancelled) throw PutFailure(PutError.Failed)
            val data = reply.map
            if (!last) {
                val next = (data["next"] as? JsonPrimitive)?.doubleOrNull
                if (data.flag("done") || next != (seq + 1).toDouble()) throw PutFailure(PutError.Failed)
                continue
            }
            val path = data.text("path")
            val name = data.text("name")
            if (!data.flag("done") || path == null || name == null) throw PutFailure(PutError.Failed)
            return PutResult(path, name)
        }
    } catch (error: DeskFailure) {
        throw PutFailure(fromFailure(error.code, error.detail))
    } catch (error: CancellationException) {
        throw error
    }
    throw PutFailure(PutError.Failed)
}

package dev.ccm.orrery.remote.remote.wire

import kotlinx.serialization.json.JsonObject

object CloseCode {
    const val HANDSHAKE = 4400
    const val REVOKED = 4401
    const val DESKTOP_REPLACED = 4409
    const val PROTO_TOO_OLD = 4426
    const val RATE = 4429
    const val GATEWAY_DOWN = 4503
}

class RemoteCommandException(val code: String, val detail: String? = null) : Exception("$code${detail?.let { " ($it)" } ?: ""}")

class PtyChunk(val stream: Int, val bytes: ByteArray)

typealias Commander = suspend (type: String, fields: JsonObject?) -> JsonObject

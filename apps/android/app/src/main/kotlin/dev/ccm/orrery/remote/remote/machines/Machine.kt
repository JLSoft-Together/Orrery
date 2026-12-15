package dev.ccm.orrery.remote.remote.machines

import java.nio.ByteBuffer
import java.util.Base64
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull

const val MAX_MACHINE_ALIAS = 40

data class RelayToken(val token: String, val exp: Long) {
    fun expired(nowSeconds: Long): Boolean = nowSeconds >= exp

    companion object {
        fun parse(token: String): RelayToken? = runCatching {
            val padded = token.padEnd((token.length + 3) / 4 * 4, '=')
            val bytes = Base64.getUrlDecoder().decode(padded)
            if (bytes.size < 41) return null
            val exp = ByteBuffer.wrap(bytes, bytes.size - 40, 8).long
            RelayToken(token, exp)
        }.getOrNull()
    }
}

fun cleanAlias(raw: String?): String? {
    if (raw == null) return null
    val kept = buildString {
        raw.codePoints().forEach { r ->
            val drop = r < 0x20 || r in 0x7f..0x9f || r == 0xad || r in 0x200b..0x200f ||
                r in 0x2028..0x202e || r in 0x2060..0x206f || r == 0xfeff
            if (!drop) appendCodePoint(r)
        }
    }
    val trimmed = kept.trim()
    if (trimmed.isEmpty()) return null
    val cut = trimmed.codePoints().limit(MAX_MACHINE_ALIAS.toLong()).toArray()
    val text = String(cut, 0, cut.size).trim()
    return text.ifEmpty { null }
}

data class Machine(
    val id: String,
    val name: String,
    val mkey: ByteArray,
    val pairedAt: Long,
    val lastHost: String? = null,
    val lastPort: Int? = null,
    val relayUrl: String? = null,
    val relayToken: RelayToken? = null,
    val revoked: Boolean = false,
    val alias: String? = null,
) {
    val displayName: String
        get() = alias ?: name

    fun withAlias(next: String?): Machine = copy(alias = next)

    fun toPublicJson(): JsonObject = buildJsonObject {
        put("id", JsonPrimitive(id))
        put("name", JsonPrimitive(name))
        put("mkey", JsonPrimitive(Base64.getUrlEncoder().encodeToString(mkey)))
        put("pairedAt", JsonPrimitive(pairedAt))
        put("lastHost", lastHost?.let { JsonPrimitive(it) } ?: JsonNull)
        put("lastPort", lastPort?.let { JsonPrimitive(it) } ?: JsonNull)
        put("relayUrl", relayUrl?.let { JsonPrimitive(it) } ?: JsonNull)
        put("revoked", JsonPrimitive(revoked))
        if (alias != null) put("alias", JsonPrimitive(alias))
    }

    override fun equals(other: Any?): Boolean =
        other is Machine && id == other.id && name == other.name && mkey.contentEquals(other.mkey) &&
            pairedAt == other.pairedAt && lastHost == other.lastHost && lastPort == other.lastPort &&
            relayUrl == other.relayUrl && relayToken == other.relayToken && revoked == other.revoked && alias == other.alias

    override fun hashCode(): Int = id.hashCode() * 31 + mkey.contentHashCode()

    companion object {
        fun fromPublicJson(json: JsonObject, token: RelayToken?): Machine? = runCatching {
            fun str(key: String): String? = (json[key] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull
            val id = str("id") ?: return null
            val name = str("name") ?: return null
            val mkey = Base64.getUrlDecoder().decode(str("mkey") ?: return null)
            val pairedAt = (json["pairedAt"] as? JsonPrimitive)?.let { it.longOrNull ?: it.contentOrNull?.toDoubleOrNull()?.toLong() } ?: return null
            Machine(
                id = id,
                name = name,
                mkey = mkey,
                pairedAt = pairedAt,
                lastHost = str("lastHost"),
                lastPort = (json["lastPort"] as? JsonPrimitive)?.let { it.intOrNull ?: it.contentOrNull?.toDoubleOrNull()?.toInt() },
                relayUrl = str("relayUrl"),
                relayToken = token,
                revoked = (json["revoked"] as? JsonPrimitive)?.booleanOrNull == true,
                alias = cleanAlias(str("alias")),
            )
        }.getOrNull()

        internal fun idOf(json: JsonObject): String? = (json["id"] as? JsonPrimitive)?.takeIf { it.isString }?.jsonPrimitive?.contentOrNull
    }
}

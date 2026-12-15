package dev.ccm.orrery.remote.feature.migration.domain

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull

data class LegacyMachine(
    val id: String,
    val name: String,
    val mkey: ByteArray,
    val revoked: Boolean,
    val alias: String?,
    val raw: JsonObject,
) {
    override fun equals(other: Any?): Boolean = other is LegacyMachine && other.id == id && other.raw == raw
    override fun hashCode(): Int = id.hashCode() * 31 + raw.hashCode()
}

object LegacyMachines {
    const val TOKEN_PREFIX = "remote.relay_token."
    const val STATIC_KEY = "remote.static_key"
    const val DEVICE_ID = "remote.device_id"

    private val json = Json { ignoreUnknownKeys = true }

    fun parse(text: String): List<LegacyMachine> {
        val root = runCatching { json.parseToJsonElement(text) }.getOrNull() as? JsonArray ?: return emptyList()
        return root.mapNotNull { entry -> (entry as? JsonObject)?.let(::machineOf) }
    }

    private fun machineOf(obj: JsonObject): LegacyMachine? {
        val id = (obj["id"] as? JsonPrimitive)?.contentOrNull ?: return null
        val name = (obj["name"] as? JsonPrimitive)?.contentOrNull ?: return null
        val mkeyText = (obj["mkey"] as? JsonPrimitive)?.contentOrNull ?: return null
        val mkey = FlutterSecureFormat.decodeUrlKey(mkeyText)?.takeIf { it.size == 32 } ?: return null
        val revoked = (obj["revoked"] as? JsonPrimitive)?.booleanOrNull ?: false
        val alias = (obj["alias"] as? JsonPrimitive)?.contentOrNull?.trim()?.takeIf { it.isNotEmpty() }
        return LegacyMachine(id, name, mkey, revoked, alias, obj)
    }

    fun tokenKey(machineId: String): String = TOKEN_PREFIX + machineId
}

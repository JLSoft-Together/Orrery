package dev.ccm.orrery.remote.feature.push.domain

import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive

private val projectPattern = Regex("^[a-z0-9][a-z0-9-]{0,62}$")
private val valuePattern = Regex("^[A-Za-z0-9:_.\\-]{1,256}$")

data class PushConfig(val apiKey: String, val appId: String, val senderId: String, val projectId: String) {
    fun toJson(): JsonObject = buildJsonObject {
        put("apiKey", JsonPrimitive(apiKey))
        put("appId", JsonPrimitive(appId))
        put("senderId", JsonPrimitive(senderId))
        put("projectId", JsonPrimitive(projectId))
    }

    companion object {
        fun tryParse(json: JsonElement?): PushConfig? {
            val obj = json as? JsonObject ?: return null
            fun field(name: String): String? = (obj[name] as? JsonPrimitive)?.takeIf { it.isString }?.contentOrNull
            val key = field("apiKey") ?: return null
            val app = field("appId") ?: return null
            val sender = field("senderId") ?: return null
            val project = field("projectId") ?: return null
            if (!valuePattern.matches(key) || !valuePattern.matches(app) || !valuePattern.matches(sender)) return null
            if (!projectPattern.matches(project)) return null
            return PushConfig(key, app, sender, project)
        }

        fun stringOf(obj: JsonObject, name: String): String? = obj[name]?.jsonPrimitive?.contentOrNull
    }
}

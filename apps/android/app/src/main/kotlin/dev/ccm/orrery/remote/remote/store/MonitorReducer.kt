package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject

const val ACTIVITY_CAP = 500

object MonitorReducer {
    fun apply(snapshot: JsonObject, events: List<JsonElement>): JsonObject {
        val editor = SnapshotEditor(snapshot)
        for (event in events) editor.apply(event)
        return editor.build()
    }
}

private class SnapshotEditor(base: JsonObject) {
    private val top = LinkedHashMap<String, JsonElement>(base)
    private val lists = HashMap<String, MutableList<JsonElement>>()

    fun build(): JsonObject {
        lists["activity"]?.let { list ->
            if (list.size > ACTIVITY_CAP) list.subList(0, list.size - ACTIVITY_CAP).clear()
        }
        for ((key, list) in lists) top[key] = JsonArray(list)
        return JsonObject(top)
    }

    fun apply(raw: JsonElement) {
        val event = raw as? JsonObject ?: return
        val payload = event["payload"]
        when (event["type"].asString()) {
            "terminal.created" -> upsert("terminals", payload)
            "terminal.updated" -> merge("terminals", payload)
            "terminal.removed" -> remove("terminals", payload)
            "agent.created" -> upsert("agents", payload)
            "agent.updated" -> merge("agents", payload)
            "agent.removed" -> remove("agents", payload)
            "link.created" -> upsert("peerLinks", payload)
            "link.updated" -> merge("peerLinks", payload)
            "link.removed" -> remove("peerLinks", payload)
            "activity" -> if (payload is JsonObject) list("activity", create = true)!!.add(payload)
            "sessions.loading" -> fromField(payload, "loading", "loading")
            "usage.reset" -> top["usage"] = payload.orJsonNull()
            "usage.updated" -> {
                val usage = top["usage"]
                if (usage is JsonObject && payload is JsonObject) {
                    top["usage"] = JsonObject(LinkedHashMap(usage).apply { put("buckets", payload["buckets"].orJsonNull()) })
                }
            }
            "favorites.updated" -> fromField(payload, "favorites", "favorites")
            "jobs.updated" -> fromField(payload, "jobs", "jobs")
            "limits.updated" -> top["limits"] = payload.orJsonNull()
            "codexLimits.updated" -> top["codexLimits"] = payload.orJsonNull()
            "response.updated" -> top["response"] = payload.orJsonNull()
            "models.updated" -> fromField(payload, "modelNames", "modelNames")
            "snooze.updated" -> fromField(payload, "snoozes", "snoozes")
            "resources" -> top["resources"] = payload.orJsonNull()
            "notify.settings" -> top["notify"] = payload.orJsonNull()
            "sensitive.settings" -> top["sensitive"] = payload.orJsonNull()
        }
    }

    private fun fromField(payload: JsonElement?, key: String, field: String) {
        if (payload is JsonObject) top[key] = payload[field].orJsonNull()
    }

    private fun list(key: String, create: Boolean): MutableList<JsonElement>? {
        lists[key]?.let { return it }
        val current = top[key]
        val list: MutableList<JsonElement> = when {
            current is JsonArray -> ArrayList(current)
            create -> ArrayList()
            else -> return null
        }
        if (current !is JsonArray) top[key] = JsonNull
        lists[key] = list
        return list
    }

    private fun indexOf(list: List<JsonElement>, id: JsonElement?): Int =
        list.indexOfFirst { it is JsonObject && idOf(it) == id }

    private fun upsert(key: String, item: JsonElement?) {
        if (item !is JsonObject) return
        val list = list(key, create = true)!!
        val index = indexOf(list, idOf(item))
        if (index >= 0) list[index] = item else list.add(item)
    }

    private fun merge(key: String, patch: JsonElement?) {
        if (patch !is JsonObject) return
        val list = list(key, create = false) ?: return
        val index = indexOf(list, idOf(patch))
        if (index < 0) return
        val current = list[index] as JsonObject
        list[index] = JsonObject(LinkedHashMap(current).apply { putAll(patch) })
    }

    private fun remove(key: String, payload: JsonElement?) {
        if (payload !is JsonObject) return
        val list = list(key, create = false) ?: return
        val id = idOf(payload)
        list.removeAll { it is JsonObject && idOf(it) == id }
    }

    private fun idOf(item: JsonObject): JsonElement? = item["id"].orNull()
}

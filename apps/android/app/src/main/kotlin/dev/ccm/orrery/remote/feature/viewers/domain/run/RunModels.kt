package dev.ccm.orrery.remote.feature.viewers.domain.run

import dev.ccm.orrery.remote.feature.viewers.domain.objects
import dev.ccm.orrery.remote.feature.viewers.domain.samePath
import dev.ccm.orrery.remote.feature.viewers.domain.str
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

const val RUN_LINES_MAX = 200

val RunLiveStates = setOf("before-launch", "building", "installing", "launching", "starting", "running", "reloading", "stopping")

data class RunConfigInfo(val id: String, val name: String, val type: String) {
    companion object {
        fun parseAll(raw: JsonElement?): List<RunConfigInfo> = raw.objects().mapNotNull { m ->
            val id = m["id"].str() ?: return@mapNotNull null
            RunConfigInfo(id, m["name"].str() ?: id, m["type"].str() ?: "custom")
        }
    }
}

data class RunDeviceInfo(val id: String, val name: String, val ready: Boolean) {
    companion object {
        fun parseAll(raw: JsonElement?): List<RunDeviceInfo> = raw.objects().mapNotNull { m ->
            val id = m["id"].str() ?: return@mapNotNull null
            val state = m["state"].str()
            RunDeviceInfo(id, m["name"].str() ?: id, state == null || state == "ready")
        }
    }
}

data class RunSessionInfo(
    val id: String,
    val configName: String,
    val state: String,
    val cwd: String,
    val deviceName: String? = null,
    val progress: String? = null,
    val failure: String? = null,
) {
    val live: Boolean
        get() = state in RunLiveStates

    fun belongsTo(root: String): Boolean = cwd.isEmpty() || samePath(cwd, root)

    companion object {
        fun parse(raw: JsonElement?): RunSessionInfo? {
            val m = raw as? JsonObject ?: return null
            val id = m["id"].str() ?: return null
            return RunSessionInfo(
                id = id,
                configName = m["configName"].str().orEmpty(),
                state = m["state"].str() ?: "stopped",
                cwd = m["cwd"].str().orEmpty(),
                deviceName = m["deviceName"].str(),
                progress = m["progress"].str(),
                failure = (m["failure"] as? JsonObject)?.get("code").str(),
            )
        }

        fun parseAll(raw: JsonElement?): List<RunSessionInfo> =
            (raw as? JsonArray)?.mapNotNull { parse(it) }.orEmpty()
    }
}

data class RunLine(val text: String, val level: String?, val stream: String)

data class RunBoard(
    val sessions: Map<String, RunSessionInfo> = emptyMap(),
    val logs: Map<String, List<RunLine>> = emptyMap(),
) {
    val ordered: List<RunSessionInfo>
        get() = sessions.values.sortedByDescending { it.live }

    fun withSessions(list: List<RunSessionInfo>, root: String): RunBoard =
        copy(sessions = sessions + list.filter { it.belongsTo(root) }.associateBy { it.id })

    fun onEvent(event: JsonObject, root: String): RunBoard {
        if (event["t"].str() != "run.event") return this
        val body = event["event"] as? JsonObject ?: return this
        return when (body["type"].str()) {
            "session" -> {
                val session = RunSessionInfo.parse(body["session"])
                if (session != null && session.belongsTo(root)) copy(sessions = sessions + (session.id to session)) else this
            }
            "log" -> {
                val id = body["sessionId"].str() ?: return this
                val added = body["lines"].objects().map { RunLine(it["text"].str().orEmpty(), it["level"].str(), it["stream"].str() ?: "app") }
                copy(logs = logs + (id to (logs[id].orEmpty() + added).takeLast(RUN_LINES_MAX)))
            }
            else -> this
        }
    }
}

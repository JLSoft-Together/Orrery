package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.core.kit.RailState
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import kotlin.math.roundToInt
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

data class MonitorAgent(
    val id: String,
    val rail: RailState,
    val depth: Int,
    val name: String? = null,
    val model: String? = null,
    val tool: String? = null,
    val toolSummary: String? = null,
    val contextPct: Int? = null,
    val totalTokens: Int? = null,
)

data class MonitorSession(
    val terminalId: String,
    val title: String,
    val rail: RailState,
    val subagents: List<MonitorAgent>,
    val alias: String? = null,
    val provider: String? = null,
    val branch: String? = null,
    val model: String? = null,
    val tool: String? = null,
    val toolSummary: String? = null,
    val contextPct: Int? = null,
    val totalTokens: Int? = null,
    val waitingFor: String? = null,
    val statusSinceMillis: Long? = null,
)

data class MonitorProject(val name: String, val cwd: String?, val sessions: List<MonitorSession>)

fun railOfStatus(status: String?): RailState = when (status) {
    "working" -> RailState.Working
    "waiting" -> RailState.Asked
    "error", "failed" -> RailState.Failed
    "completed", "done" -> RailState.Done
    else -> RailState.Idle
}

private fun railRank(rail: RailState): Int = when (rail) {
    RailState.Failed -> 0
    RailState.Asked -> 1
    RailState.Working -> 2
    else -> 3
}

private fun modelName(names: JsonElement?, model: String?): String? {
    if (model == null) return null
    return names.asObject()?.get(model)?.let { str(it) } ?: model
}

private fun percent(value: JsonElement?): Int? = value.asNumber()?.takeIf { it.isFinite() }?.roundToInt()?.coerceIn(0, 100)

fun baseName(path: String): String {
    val parts = path.replace('\\', '/').split('/').filter { it.isNotEmpty() }
    return parts.lastOrNull() ?: path
}

fun parseMonitor(snapshot: JsonObject?): List<MonitorProject> {
    if (snapshot == null) return emptyList()
    val names = snapshot["modelNames"]
    val agents = maps(snapshot["agents"])
    val grouped = LinkedHashMap<String, MutableList<MonitorSession>>()
    val cwdOf = HashMap<String, String?>()
    for (t in maps(snapshot["terminals"])) {
        val id = str(t["id"]) ?: continue
        val mine = agents.filter { str(it["terminalId"]) == id }
        val main = mine.firstOrNull { str(it["role"]) == "main" }
        val subs = mine.filter { str(it["role"]) == "subagent" }
        val byParent = LinkedHashMap<String?, MutableList<JsonObject>>()
        for (s in subs) byParent.getOrPut(str(s["parentId"])) { mutableListOf() }.add(s)
        val known = subs.map { str(it["id"]) }.toSet()
        val mainId = str(main?.get("id"))
        val ordered = mutableListOf<MonitorAgent>()
        val visited = HashSet<String>()
        fun walk(parent: String?, depth: Int) {
            for (s in byParent[parent].orEmpty()) {
                val sid = str(s["id"]) ?: ""
                if (sid.isNotEmpty() && !visited.add(sid)) continue
                ordered.add(
                    MonitorAgent(
                        id = sid,
                        rail = railOfStatus(str(s["status"])),
                        depth = depth,
                        name = str(s["name"]) ?: str(s["description"]) ?: str(s["type"]),
                        model = modelName(names, str(s["model"])),
                        tool = str(s["currentTool"]),
                        toolSummary = str(s["currentToolSummary"]),
                        contextPct = percent(s["contextPct"]),
                        totalTokens = intOrNull(s["totalTokens"]),
                    ),
                )
                walk(str(s["id"]), depth + 1)
            }
        }
        walk(mainId, 1)
        for (parent in byParent.keys.toList()) {
            if (parent != null && parent != mainId && parent !in known) walk(parent, 1)
        }
        if (mainId != null) walk(null, 1)
        val cwd = str(t["cwd"])
        val key = cwd?.replace('\\', '/')?.lowercase() ?: ""
        cwdOf[key] = cwd
        grouped.getOrPut(key) { mutableListOf() }.add(
            MonitorSession(
                terminalId = id,
                title = str(t["alias"]) ?: str(t["title"]) ?: id,
                alias = str(t["alias"]),
                rail = railOfStatus(str(t["status"])),
                subagents = ordered,
                provider = str(t["provider"]),
                branch = str(t["gitBranch"]),
                model = modelName(names, str(main?.get("model"))),
                tool = str(main?.get("currentTool")),
                toolSummary = str(main?.get("currentToolSummary")),
                contextPct = percent(main?.get("contextPct")),
                totalTokens = intOrNull(main?.get("totalTokens")),
                waitingFor = str(t["waitingFor"]),
                statusSinceMillis = parseIsoMillis(str(t["statusSince"])),
            ),
        )
    }
    val projects = grouped.map { (key, sessions) ->
        val cwd = cwdOf[key]
        MonitorProject(if (key.isEmpty() || cwd == null) "" else baseName(cwd), cwd, sessions.sortedBy { railRank(it.rail) })
    }
    return projects.sortedBy { p -> p.sessions.minOf { railRank(it.rail) } }
}

package dev.ccm.orrery.remote.feature.machinestate.domain

import dev.ccm.orrery.remote.remote.role.roleOfHello
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.cleanCount
import dev.ccm.orrery.remote.remote.store.cleanText
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val STATE_MAX_PROJECTS = 6
const val STATE_NAME_MAX = 80
const val STATE_COUNT_MAX = 100_000L
const val STATE_AGENTS_MAX = 16

private val HANDOFF_NAME = Regex("""HANDOFF[A-Za-z0-9._-]{0,100}\.md""")
private val PANE_KEY = Regex("""[A-Za-z0-9._:@-]{1,128}""")

data class HandoffRef(val name: String, val atMs: Long)

data class ProjectState(
    val name: String,
    val branch: String? = null,
    val ahead: Long? = null,
    val behind: Long? = null,
    val handoff: HandoffRef? = null,
    val pipeline: Int = 0,
    val agents: List<String> = emptyList(),
) {
    val hasSync: Boolean
        get() = ahead != null || behind != null

    val canHandoff: Boolean
        get() = handoff != null && agents.isNotEmpty()
}

data class MachineState(val at: Long, val panes: Int, val projects: List<ProjectState>) {
    val latestHandoff: HandoffRef?
        get() = newestHandoff(projects)
}

data class HandoffTarget(val paneKey: String, val title: String)

fun parseHandoff(raw: JsonElement?): HandoffRef? {
    val obj = raw.asObject() ?: return null
    val name = obj["name"].asString() ?: return null
    val at = obj["at"].asNumber() ?: return null
    if (!HANDOFF_NAME.matches(name)) return null
    if (!at.isFinite() || at <= 0) return null
    return HandoffRef(name, at.toLong())
}

fun parseProject(raw: JsonElement?): ProjectState? {
    val obj = raw.asObject() ?: return null
    val name = obj["name"].cleanText(STATE_NAME_MAX)
    if (name.isEmpty()) return null
    val agents = ArrayList<String>()
    for (item in obj["agents"].asArray().orEmpty()) {
        val key = item.asString() ?: continue
        if (PANE_KEY.matches(key) && key !in agents) {
            agents += key
            if (agents.size == STATE_AGENTS_MAX) break
        }
    }
    return ProjectState(
        name = name,
        branch = obj["branch"].cleanText(STATE_NAME_MAX).ifEmpty { null },
        ahead = obj["ahead"].cleanCount(STATE_COUNT_MAX),
        behind = obj["behind"].cleanCount(STATE_COUNT_MAX),
        handoff = parseHandoff(obj["handoff"]),
        pipeline = (obj["pipeline"].cleanCount(STATE_COUNT_MAX) ?: 0L).toInt(),
        agents = agents,
    )
}

fun parseMachineState(raw: JsonElement?): MachineState? {
    val obj = raw.asObject() ?: return null
    val projects = ArrayList<ProjectState>()
    for (item in obj["projects"].asArray().orEmpty()) {
        val project = parseProject(item) ?: continue
        projects += project
        if (projects.size == STATE_MAX_PROJECTS) break
    }
    val at = obj["at"].asNumber()?.takeIf { it.isFinite() }?.toLong() ?: 0L
    return MachineState(at, (obj["panes"].cleanCount(STATE_COUNT_MAX) ?: 0L).toInt(), projects)
}

fun machineStateFromReply(reply: JsonObject): MachineState? = parseMachineState(reply["data"].asObject() ?: reply)

fun newestHandoff(projects: Iterable<ProjectState>): HandoffRef? {
    var best: HandoffRef? = null
    for (project in projects) {
        val handoff = project.handoff ?: continue
        if (best == null || handoff.atMs > best.atMs) best = handoff
    }
    return best
}

fun canHandoffRole(hello: JsonObject?): Boolean = roleOfHello(hello).canFull

fun handoffTargets(agents: List<String>, titles: Map<String, String>): List<HandoffTarget> =
    agents.map { key -> HandoffTarget(key, titles[key].orEmpty().ifEmpty { key }) }

fun paneTitles(workspace: JsonObject?): Map<String, String> {
    val titles = LinkedHashMap<String, String>()
    for (tab in workspace?.get("tabs").asArray().orEmpty()) {
        for (pane in tab.asObject()?.get("panes").asArray().orEmpty()) {
            val obj = pane.asObject() ?: continue
            val key = obj["key"].asString() ?: continue
            titles[key] = obj["title"].asString().orEmpty()
        }
    }
    return titles
}

fun handoffFields(paneKey: String, name: String): JsonObject = buildJsonObject {
    put("paneKey", JsonPrimitive(paneKey))
    put("name", JsonPrimitive(name))
}

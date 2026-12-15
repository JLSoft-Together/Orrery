package dev.ccm.orrery.remote.feature.workspace.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.serialization.json.JsonObject

val WAIT_KEYS = setOf("permission", "question", "other")

fun previewLines(pane: PaneInfo, tool: String?, toolSummary: String?, subagentsText: String, statusLabel: String): List<String> {
    val lines = ArrayList<String>()
    val wait = pane.waitText
    if (pane.isAsked && wait != null && wait !in WAIT_KEYS) {
        lines += wait.split('\n').filter { it.isNotBlank() }
    }
    if (tool != null) lines += "● " + listOfNotNull(tool, toolSummary).joinToString(", ")
    if (pane.subagents > 0) lines += "✻ $subagentsText"
    if (lines.isEmpty()) lines += statusLabel
    return lines
}

enum class MissionFilter { All, Needs, Running, Done, Idle }

fun matches(filter: MissionFilter, pane: PaneInfo): Boolean = when (filter) {
    MissionFilter.All -> true
    MissionFilter.Needs -> pane.needsUser
    MissionFilter.Running -> pane.isRunning
    MissionFilter.Done -> pane.isDone && !pane.needsUser
    MissionFilter.Idle -> !pane.needsUser && !pane.isDone && !pane.isRunning
}

fun paneChipLabels(panes: List<PaneInfo>, labelOf: (String?) -> String): List<String> {
    val totals = HashMap<String, Int>()
    panes.forEach { totals.merge(labelOf(it.agent), 1, Int::plus) }
    val seen = HashMap<String, Int>()
    return panes.map { pane ->
        val base = labelOf(pane.agent)
        val n = seen.merge(base, 1, Int::plus) ?: 1
        if ((totals[base] ?: 0) > 1) "$base $n" else base
    }
}

fun resolveTab(model: WorkspaceModel, keptKey: String?): TabInfo? {
    if (model.tabs.isEmpty()) return null
    val kept = keptKey?.let(model::tab)
    if (kept != null) return kept
    return model.tabs.firstOrNull { it.needsUser } ?: model.tabs.first()
}

fun resolvePane(tab: TabInfo, keptKey: String?): PaneInfo? =
    keptKey?.let(tab::pane) ?: tab.panes.firstOrNull { it.needsUser } ?: tab.panes.firstOrNull()

fun paneIndex(tab: TabInfo, paneKey: String?): Int {
    if (paneKey != null) {
        val found = tab.panes.indexOfFirst { it.key == paneKey }
        if (found >= 0) return found
    }
    val needs = tab.panes.indexOfFirst { it.needsUser }
    return if (needs >= 0) needs else 0
}

data class ProjectChoice(val dir: String, val label: String, val favorite: Boolean)

fun projectChoices(snapshot: JsonObject?, model: WorkspaceModel): List<ProjectChoice> {
    val seen = HashSet<String>()
    val out = ArrayList<ProjectChoice>()
    val favorites = snapshot?.get("favorites").asArray()
    for (item in favorites.orEmpty()) {
        val obj = item.asObject() ?: continue
        val dir = obj["dir"].asString() ?: continue
        if (!seen.add(dir)) continue
        val label = obj["label"].asString()
        out += ProjectChoice(dir, if (!label.isNullOrEmpty()) label else baseName(dir), true)
    }
    for (tab in model.tabs) {
        val dir = tab.project
        if (dir != null && seen.add(dir)) out += ProjectChoice(dir, baseName(dir), false)
    }
    return out
}

package dev.ccm.orrery.remote.feature.workspace.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.isTrue
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

enum class Rail { Failed, Asked, Ended, Working, Subagents, Done, Starting, Idle, Parked }

fun railOf(value: String?): Rail = when (value) {
    "failed" -> Rail.Failed
    "asked" -> Rail.Asked
    "ended" -> Rail.Ended
    "working" -> Rail.Working
    "subagents" -> Rail.Subagents
    "done" -> Rail.Done
    "starting" -> Rail.Starting
    "parked" -> Rail.Parked
    else -> Rail.Idle
}

enum class Axis { Row, Col }

sealed interface LayoutNode {
    val leaves: List<String>

    data class Leaf(val key: String) : LayoutNode {
        override val leaves: List<String> = listOf(key)
    }

    data class Split(val axis: Axis, val ratio: Double, val a: LayoutNode, val b: LayoutNode) : LayoutNode {
        override val leaves: List<String> = a.leaves + b.leaves
    }

    companion object {
        fun parse(raw: JsonElement?): LayoutNode? {
            val obj = raw.asObject() ?: return null
            val pane = obj["pane"].asString()
            if (pane != null) return Leaf(pane)
            val dir = obj["dir"].asString()
            val a = parse(obj["a"])
            val b = parse(obj["b"])
            if ((dir != "row" && dir != "col") || a == null || b == null) return null
            val ratio = (obj["ratio"].asNumber() ?: 0.5).coerceIn(0.1, 0.9)
            return Split(if (dir == "row") Axis.Row else Axis.Col, ratio, a, b)
        }
    }
}

const val QUESTION_MAX = 300

data class PaneInfo(
    val key: String,
    val kind: String,
    val title: String,
    val rail: Rail,
    val subagents: Int,
    val dirty: Boolean,
    val busy: Boolean,
    val preset: String? = null,
    val agent: String? = null,
    val cwd: String? = null,
    val branch: String? = null,
    val waitText: String? = null,
    val attention: String? = null,
    val sessionId: String? = null,
    val terminalId: String? = null,
    val inboxReason: String? = null,
    val inboxSince: String? = null,
    val question: String? = null,
    val snoozed: Boolean = false,
) {
    val isTerm: Boolean get() = kind == "term"
    val isAsked: Boolean get() = rail == Rail.Asked
    val needsUser: Boolean get() = rail == Rail.Asked || rail == Rail.Failed
    val isDone: Boolean get() = attention == "done" || rail == Rail.Done
    val isWaiting: Boolean get() = attention == "waiting"
    val canAttach: Boolean get() = isTerm && sessionId != null
    val isAgent: Boolean get() = isTerm && (agent == "claude" || agent == "codex")
    val isRunning: Boolean get() = rail == Rail.Working || rail == Rail.Subagents

    fun withTitle(next: String): PaneInfo = copy(title = next)

    companion object {
        fun parse(raw: JsonElement?): PaneInfo? {
            val obj = raw.asObject() ?: return null
            val key = obj["key"].asString() ?: return null
            fun text(name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }
            val inbox = obj["inbox"].asObject()
            val reason = inbox?.get("reason").asString()?.takeIf { it in INBOX_REASONS }
            return PaneInfo(
                key = key,
                kind = text("kind") ?: "term",
                title = text("title") ?: key,
                rail = railOf(text("rail")),
                subagents = obj["subagents"].asNumber()?.toInt() ?: 0,
                dirty = obj["dirty"].isTrue(),
                busy = obj["busy"].isTrue(),
                preset = text("preset"),
                agent = text("agent"),
                cwd = text("cwd"),
                branch = text("branch"),
                waitText = text("waitText"),
                attention = text("attention"),
                sessionId = text("sessionId"),
                terminalId = text("terminalId"),
                inboxReason = reason,
                inboxSince = if (reason == null) null else inbox?.get("since").asString()?.takeIf { it.isNotEmpty() }?.take(INBOX_TEXT_MAX),
                question = text("question")?.take(QUESTION_MAX),
                snoozed = obj["snoozed"].isTrue(),
            )
        }
    }
}

data class TabInfo(
    val key: String,
    val tree: LayoutNode?,
    val panes: List<PaneInfo>,
    val name: String? = null,
    val project: String? = null,
    val zoom: String? = null,
    val folded: Boolean = false,
) {
    fun pane(paneKey: String): PaneInfo? = panes.firstOrNull { it.key == paneKey }

    val displayName: String
        get() {
            if (!name.isNullOrEmpty()) return name
            val path = project
            if (path != null) return baseName(path)
            return if (panes.isEmpty()) key else panes.first().title
        }

    val needsUser: Boolean get() = panes.any { it.needsUser }

    companion object {
        fun parse(raw: JsonElement?): TabInfo? {
            val obj = raw.asObject() ?: return null
            val key = obj["key"].asString() ?: return null
            val byKey = LinkedHashMap<String, PaneInfo>()
            val order = ArrayList<String>()
            for (item in obj["panes"].asArray().orEmpty()) {
                val pane = PaneInfo.parse(item) ?: continue
                byKey[pane.key] = pane
                order += pane.key
            }
            val tree = LayoutNode.parse(obj["tree"])
            val ordered = ArrayList<PaneInfo>()
            for (k in tree?.leaves.orEmpty()) byKey.remove(k)?.let { ordered += it }
            for (k in order) byKey.remove(k)?.let { ordered += it }
            fun text(name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }
            return TabInfo(
                key = key,
                name = text("name"),
                project = text("project"),
                tree = tree,
                zoom = text("zoom"),
                folded = obj["folded"].isTrue(),
                panes = ordered,
            )
        }
    }
}

fun baseName(path: String): String {
    val trimmed = path.trimEnd('/', '\\')
    val index = trimmed.lastIndexOfAny(charArrayOf('/', '\\'))
    return if (index < 0) trimmed else trimmed.substring(index + 1)
}

data class ProjectInfo(val id: String, val path: String?, val tabs: List<TabInfo>) {
    val name: String? get() = path?.let(::baseName)
    val panes: List<PaneInfo> get() = tabs.flatMap { it.panes }
    val paneCount: Int get() = tabs.sumOf { it.panes.size }
    val needsCount: Int get() = panes.count { it.needsUser }
    val workingCount: Int get() = panes.count { it.isRunning }
    val doneCount: Int get() = panes.count { it.isDone && !it.needsUser }
}

data class WorkspaceModel(val tabs: List<TabInfo>, val closedCount: Int, val inboxMode: Boolean = false) {
    fun tab(key: String): TabInfo? = tabs.firstOrNull { it.key == key }

    fun tabOfPane(paneKey: String): TabInfo? = tabs.firstOrNull { it.pane(paneKey) != null }

    val panes: List<PaneInfo> get() = tabs.flatMap { it.panes }

    val projects: List<ProjectInfo>
        get() {
            val order = ArrayList<String>()
            val grouped = HashMap<String, MutableList<TabInfo>>()
            for (tab in tabs) {
                val id = tab.project ?: ""
                if (!grouped.containsKey(id)) order += id
                grouped.getOrPut(id) { ArrayList() } += tab
            }
            val list = order.map { id -> ProjectInfo(id, id.ifEmpty { null }, grouped.getValue(id)) }
            return list.withIndex().sortedWith(compareByDescending<IndexedValue<ProjectInfo>> { it.value.needsCount }.thenBy { it.index }).map { it.value }
        }

    fun withAliases(aliases: Map<String, String>): WorkspaceModel {
        if (aliases.isEmpty()) return this
        return copy(
            tabs = tabs.map { tab ->
                tab.copy(panes = tab.panes.map { pane -> pane.terminalId?.let { aliases[it] }?.let(pane::withTitle) ?: pane })
            },
        )
    }

    companion object {
        val Empty = WorkspaceModel(emptyList(), 0)

        fun parse(raw: JsonObject?): WorkspaceModel {
            if (raw == null) return Empty
            val tabs = raw["tabs"].asArray().orEmpty().mapNotNull { TabInfo.parse(it) }
            return WorkspaceModel(tabs, raw["closedCount"].asNumber()?.toInt() ?: 0, raw["inbox"].isTrue())
        }
    }
}

package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.store.ChatLast
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asNumber
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

const val INBOX_SEARCH_MIN = 8

fun showInboxSearch(total: Int, query: String): Boolean = total > INBOX_SEARCH_MIN || query.isNotBlank()

data class ChatRow(
    val pane: ChatPane,
    val tab: ChatTab,
    val project: String,
    val atMillis: Long?,
    val last: ChatLast?,
) {
    val waiting: Boolean get() = pane.rail == PaneRail.Asked
    val working: Boolean get() = pane.isRunning

    fun matches(query: String): Boolean {
        val q = query.trim().lowercase()
        if (q.isEmpty()) return true
        return "${pane.title} $project ${last?.text.orEmpty()}".lowercase().contains(q)
    }
}

data class ChatRowGroups(val waiting: List<ChatRow>, val rest: List<ChatRow>) {
    val isEmpty: Boolean get() = waiting.isEmpty() && rest.isEmpty()
}

private fun timeOf(value: JsonElement?): Long? {
    val text = value.asString()
    if (text != null) return isoMillis(text)
    val n = value.asNumber() ?: return null
    return if (n > 0) n.toLong() else null
}

fun terminalTimes(snapshot: JsonObject?): Map<String, Long> {
    val out = LinkedHashMap<String, Long>()
    for (term in snapshot?.get("terminals").asArray().orEmpty()) {
        val obj = term.asObject() ?: continue
        val id = obj["id"].asString() ?: continue
        val at = timeOf(obj["lastActivityAt"]) ?: continue
        out[id] = at
    }
    return out
}

fun contextPctOf(snapshot: JsonObject?, terminalId: String?): Int? {
    if (terminalId == null) return null
    for (agent in snapshot?.get("agents").asArray().orEmpty()) {
        val obj = agent.asObject() ?: continue
        if (obj["terminalId"].asString() != terminalId || obj["role"].asString() != "main") continue
        val pct = obj["contextPct"].asNumber()
        return if (pct != null && pct.isFinite()) Math.round(pct).toInt().coerceIn(0, 100) else null
    }
    return null
}

fun projectOf(tab: ChatTab, pane: ChatPane): String {
    val path = tab.project ?: pane.cwd
    if (!path.isNullOrEmpty()) {
        val name = baseName(path)
        if (name.isNotEmpty()) return name
    }
    return tab.displayName
}

fun buildChatRows(workspace: ChatWorkspace, snapshot: JsonObject?, lasts: Map<String, ChatLast>): List<ChatRow> {
    val times = terminalTimes(snapshot)
    val rows = ArrayList<ChatRow>()
    for (tab in workspace.tabs) {
        for (pane in tab.panes) {
            if (!pane.isTerm) continue
            val last = lasts[pane.key]
            val at = pane.terminalId?.let { times[it] } ?: last?.atMillis ?: pane.inboxSinceMillis
            rows += ChatRow(pane, tab, projectOf(tab, pane), at, last)
        }
    }
    return rows
}

private val ByTime = Comparator<ChatRow> { a, b ->
    val x = a.atMillis
    val y = b.atMillis
    when {
        x == null && y == null -> 0
        x == null -> 1
        y == null -> -1
        else -> y.compareTo(x)
    }
}

fun groupChatRows(rows: List<ChatRow>, query: String = ""): ChatRowGroups {
    val hit = rows.filter { it.matches(query) }
    val (waiting, rest) = hit.partition { it.waiting }
    return ChatRowGroups(waiting.sortedWith(ByTime), rest.sortedWith(ByTime))
}

data class ChatFacts(
    val tool: String? = null,
    val toolSummary: String? = null,
    val toolSinceMillis: Long? = null,
    val statusSinceMillis: Long? = null,
) {
    companion object {
        val None = ChatFacts()

        fun of(snapshot: JsonObject?, terminalId: String?): ChatFacts {
            if (snapshot == null || terminalId == null) return None
            var tool: String? = null
            var summary: String? = null
            var since: Long? = null
            for (agent in snapshot["agents"].asArray().orEmpty()) {
                val obj = agent.asObject() ?: continue
                if (obj["terminalId"].asString() != terminalId || obj["role"].asString() != "main") continue
                val name = obj["currentTool"].asString()
                if (!name.isNullOrEmpty()) {
                    tool = name
                    summary = obj["currentToolSummary"].asString()?.takeIf { it.isNotEmpty() }
                    since = isoMillis(obj["currentToolStartedAt"].asString())
                }
                break
            }
            var statusSince: Long? = null
            for (term in snapshot["terminals"].asArray().orEmpty()) {
                val obj = term.asObject() ?: continue
                if (obj["id"].asString() == terminalId) {
                    statusSince = isoMillis(obj["statusSince"].asString())
                    break
                }
            }
            return ChatFacts(tool, summary, since, statusSince)
        }
    }
}

sealed interface RowSummary {
    data class Working(val tool: String?, val toolSummary: String?) : RowSummary

    data class Question(val text: String) : RowSummary

    data class Wait(val waitText: String?) : RowSummary

    data class LastText(val text: String) : RowSummary

    data object Status : RowSummary
}

fun rowSummary(row: ChatRow, facts: ChatFacts): RowSummary {
    if (row.working) return RowSummary.Working(facts.tool, facts.toolSummary)
    if (row.waiting) {
        val question = row.pane.menuQuestion
        if (!question.isNullOrEmpty()) {
            val plain = plainLine(question)
            if (plain.isNotEmpty()) return RowSummary.Question(plain)
        }
        return RowSummary.Wait(row.pane.waitText)
    }
    val last = plainLine(row.last?.text.orEmpty())
    return if (last.isNotEmpty()) RowSummary.LastText(last) else RowSummary.Status
}

data class ProjectChoice(val dir: String, val label: String, val favorite: Boolean)

fun projectChoices(snapshot: JsonObject?, workspace: ChatWorkspace): List<ProjectChoice> {
    val seen = HashSet<String>()
    val out = ArrayList<ProjectChoice>()
    for (item in snapshot?.get("favorites").asArray().orEmpty()) {
        val obj = item.asObject() ?: continue
        val dir = obj["dir"].asString() ?: continue
        if (!seen.add(dir)) continue
        val label = obj["label"].asString()
        out += ProjectChoice(dir, if (!label.isNullOrEmpty()) label else baseName(dir), true)
    }
    for (tab in workspace.tabs) {
        val dir = tab.project
        if (dir != null && seen.add(dir)) out += ProjectChoice(dir, baseName(dir), false)
    }
    return out
}

fun recentProject(rows: List<ChatRow>, choices: List<ProjectChoice>): String? {
    val groups = groupChatRows(rows)
    for (row in groups.waiting + groups.rest) {
        val dir = row.tab.project ?: row.pane.cwd
        if (!dir.isNullOrEmpty()) return dir
    }
    return choices.firstOrNull()?.dir
}

fun sessionAliases(snapshot: JsonObject?): Map<String, String> {
    val out = LinkedHashMap<String, String>()
    for (term in snapshot?.get("terminals").asArray().orEmpty()) {
        val obj = term.asObject() ?: continue
        val id = obj["id"].asString() ?: continue
        val alias = obj["alias"].asString() ?: continue
        if (alias.isNotEmpty()) out[id] = alias
    }
    return out
}

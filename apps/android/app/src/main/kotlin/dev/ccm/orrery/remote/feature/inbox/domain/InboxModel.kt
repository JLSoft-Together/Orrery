package dev.ccm.orrery.remote.feature.inbox.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.menuItemFor
import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.isTrue
import java.time.Instant
import kotlinx.serialization.json.JsonObject

val INBOX_GROUPS = listOf("menu", "permission", "question", "clash", "error", "note", "done")
val INBOX_REASONS = setOf("menu", "permission", "question", "clash", "failed", "loop", "checks", "stuck", "note", "done")
val WAITING_GROUPS = setOf("menu", "permission", "question", "clash", "error")
val WAIT_KEYS = setOf("permission", "question", "other")
const val INBOX_TEXT_MAX = 120

fun groupOf(reason: String): String = when (reason) {
    "failed", "loop", "checks", "stuck" -> "error"
    else -> reason
}

data class InboxPane(
    val key: String,
    val kind: String,
    val title: String,
    val rail: String,
    val agent: String? = null,
    val waitText: String? = null,
    val question: String? = null,
    val terminalId: String? = null,
    val sessionId: String? = null,
    val attention: String? = null,
    val reason: String? = null,
    val since: String? = null,
    val file: String? = null,
    val peer: String? = null,
    val menu: RemoteMenu? = null,
) {
    val isTerm: Boolean get() = kind == "term"
    val isAgent: Boolean get() = isTerm && (agent == "claude" || agent == "codex")
    val isAsked: Boolean get() = rail == "asked"
    val isWaiting: Boolean get() = attention == "waiting"
    val isDone: Boolean get() = attention == "done" || rail == "done"
}

data class InboxTab(val key: String, val name: String?, val project: String?, val panes: List<InboxPane>) {
    val displayName: String
        get() {
            if (!name.isNullOrEmpty()) return name
            if (project != null) return project.trimEnd('/', '\\').substringAfterLast('/').substringAfterLast('\\')
            return panes.firstOrNull()?.title ?: key
        }
}

data class InboxWorkspace(val tabs: List<InboxTab>, val inboxMode: Boolean) {
    val loaded: Boolean get() = this !== Empty

    companion object {
        val Empty = InboxWorkspace(emptyList(), false)
    }
}

private fun text(obj: JsonObject, name: String): String? = obj[name].asString()?.takeIf { it.isNotEmpty() }

private fun paneOf(obj: JsonObject): InboxPane? {
    val key = obj["key"].asString() ?: return null
    val inbox = obj["inbox"].asObject()
    val reason = inbox?.get("reason").asString()?.takeIf { it in INBOX_REASONS }
    fun inboxText(name: String): String? =
        if (reason == null) null else inbox?.get(name).asString()?.takeIf { it.isNotEmpty() }?.take(INBOX_TEXT_MAX)
    return InboxPane(
        key = key,
        kind = text(obj, "kind") ?: "term",
        title = text(obj, "title") ?: key,
        rail = text(obj, "rail") ?: "idle",
        agent = text(obj, "agent"),
        waitText = text(obj, "waitText"),
        question = text(obj, "question")?.take(300),
        terminalId = text(obj, "terminalId"),
        sessionId = text(obj, "sessionId"),
        attention = text(obj, "attention"),
        reason = reason,
        since = inboxText("since"),
        file = inboxText("file"),
        peer = inboxText("peer"),
        menu = RemoteMenu.parse(obj["menu"]),
    )
}

fun parseInboxWorkspace(raw: JsonObject?): InboxWorkspace {
    if (raw == null) return InboxWorkspace.Empty
    val tabs = raw["tabs"].asArray().orEmpty().mapNotNull { item ->
        val obj = item.asObject() ?: return@mapNotNull null
        val key = obj["key"].asString() ?: return@mapNotNull null
        InboxTab(key, text(obj, "name"), text(obj, "project"), obj["panes"].asArray().orEmpty().mapNotNull { it.asObject()?.let(::paneOf) })
    }
    return InboxWorkspace(tabs, raw["inbox"].isTrue())
}

data class InboxRow(
    val tab: InboxTab,
    val pane: InboxPane,
    val reason: String,
    val sinceMillis: Long? = null,
    val text: String? = null,
) {
    val group: String get() = groupOf(reason)
}

private fun sinceOf(raw: String?): Long? = raw?.let { runCatching { Instant.parse(it).toEpochMilli() }.getOrNull() }

private fun rowOf(ws: InboxWorkspace, tab: InboxTab, pane: InboxPane): InboxRow? {
    if (ws.inboxMode) {
        val reason = pane.reason ?: return null
        return InboxRow(tab, pane, reason, sinceOf(pane.since))
    }
    val reason = when {
        pane.rail == "failed" -> "failed"
        pane.isAsked -> "permission"
        pane.isWaiting -> "question"
        pane.isDone -> "done"
        else -> return null
    }
    return InboxRow(tab, pane, reason, null, if (pane.isAsked) pane.waitText else null)
}

private val groupThenSince = Comparator<InboxRow> { x, y ->
    val byGroup = INBOX_GROUPS.indexOf(x.group).compareTo(INBOX_GROUPS.indexOf(y.group))
    if (byGroup != 0) return@Comparator byGroup
    val a = x.sinceMillis
    val b = y.sinceMillis
    when {
        a != null && b != null && a != b -> a.compareTo(b)
        a != null && b == null -> -1
        a == null && b != null -> 1
        else -> 0
    }
}

fun buildInboxRows(ws: InboxWorkspace): List<InboxRow> {
    val rows = ArrayList<InboxRow>()
    for (tab in ws.tabs) for (pane in tab.panes) rowOf(ws, tab, pane)?.let { rows += it }
    return rows.withIndex().sortedWith(Comparator<IndexedValue<InboxRow>> { x, y ->
        val c = groupThenSince.compare(x.value, y.value)
        if (c != 0) c else x.index.compareTo(y.index)
    }).map { it.value }
}

fun groupInboxRows(rows: List<InboxRow>): List<Pair<String, List<InboxRow>>> =
    INBOX_GROUPS.mapNotNull { group -> rows.filter { it.group == group }.takeIf { it.isNotEmpty() }?.let { group to it } }

data class MachineInbox(
    val id: String,
    val name: String,
    val workspace: InboxWorkspace,
    val live: Boolean,
    val canChat: Boolean = true,
    val chatEnabled: Boolean = false,
    val canSnooze: Boolean = false,
)

fun queueSignature(pane: InboxPane): String {
    pane.menu?.let { return "m:${it.sig}" }
    val since = sinceOf(pane.since) ?: pane.menu?.sinceMillis ?: 0L
    return "q:$since|${pane.question ?: pane.waitText ?: ""}"
}

data class AllInboxRow(
    val machineId: String,
    val machineName: String,
    val row: InboxRow,
    val live: Boolean,
    val canChat: Boolean = true,
    val chatEnabled: Boolean = false,
    val canSnooze: Boolean = false,
) {
    val key: String get() = "$machineId|${row.pane.key}|${queueSignature(row.pane)}"

    val needsUser: Boolean get() = row.group in WAITING_GROUPS

    val inlineChoices: List<RemoteMenuItem>
        get() {
            val menu = row.pane.menu ?: return emptyList()
            if (!live || !canChat || !row.pane.isTerm || !row.pane.isAsked) return emptyList()
            return menu.items.filter { menuItemFor(menu, menu.sig, it.index) != null }
        }
}

data class AllInbox(val rows: List<AllInboxRow>) {
    val waiting: Int get() = rows.count { it.needsUser }
    val isEmpty: Boolean get() = rows.isEmpty()
}

fun mergeInbox(sources: List<MachineInbox>, hidden: Set<String> = emptySet()): AllInbox {
    class Entry(val machine: Int, val index: Int, val item: AllInboxRow)
    val entries = ArrayList<Entry>()
    sources.forEachIndexed { s, source ->
        buildInboxRows(source.workspace).forEachIndexed { i, row ->
            if (row.group == "done" && !source.workspace.inboxMode) return@forEachIndexed
            val item = AllInboxRow(source.id, source.name, row, source.live, source.canChat, source.chatEnabled, source.canSnooze)
            if (item.key !in hidden) entries += Entry(s, i, item)
        }
    }
    val sorted = entries.sortedWith { x, y ->
        val c = groupThenSince.compare(x.item.row, y.item.row)
        if (c != 0) c else if (x.machine != y.machine) x.machine.compareTo(y.machine) else x.index.compareTo(y.index)
    }
    return AllInbox(sorted.map { it.item })
}

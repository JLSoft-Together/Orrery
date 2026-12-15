package dev.ccm.orrery.remote.feature.workspace.domain

import java.time.Instant

val INBOX_GROUPS = listOf("menu", "permission", "question", "clash", "error", "note", "done")

val INBOX_REASONS = setOf("menu", "permission", "question", "clash", "failed", "loop", "checks", "stuck", "note", "done")

const val INBOX_TEXT_MAX = 120

fun groupOf(reason: String): String = when (reason) {
    "failed", "loop", "checks", "stuck" -> "error"
    else -> reason
}

data class InboxRow(val tabKey: String, val pane: PaneInfo, val reason: String, val sinceMillis: Long?) {
    val group: String get() = groupOf(reason)
}

private fun sinceOf(text: String?): Long? = text?.let { runCatching { Instant.parse(it).toEpochMilli() }.getOrNull() }

private fun rowOf(model: WorkspaceModel, tab: TabInfo, pane: PaneInfo): InboxRow? {
    if (model.inboxMode) {
        val reason = pane.inboxReason ?: return null
        return InboxRow(tab.key, pane, reason, sinceOf(pane.inboxSince))
    }
    val reason = when {
        pane.rail == Rail.Failed -> "failed"
        pane.rail == Rail.Asked -> "permission"
        pane.isWaiting -> "question"
        pane.isDone -> "done"
        else -> return null
    }
    return InboxRow(tab.key, pane, reason, null)
}

fun buildInboxRows(model: WorkspaceModel): List<InboxRow> {
    val rows = ArrayList<InboxRow>()
    for (tab in model.tabs) for (pane in tab.panes) rowOf(model, tab, pane)?.let { rows += it }
    val order = Comparator<IndexedValue<InboxRow>> { x, y ->
        val byGroup = INBOX_GROUPS.indexOf(x.value.group).compareTo(INBOX_GROUPS.indexOf(y.value.group))
        if (byGroup != 0) return@Comparator byGroup
        val a = x.value.sinceMillis
        val b = y.value.sinceMillis
        when {
            a != null && b != null && a != b -> a.compareTo(b)
            a != null && b == null -> -1
            a == null && b != null -> 1
            else -> x.index.compareTo(y.index)
        }
    }
    return rows.withIndex().sortedWith(order).map { it.value }
}

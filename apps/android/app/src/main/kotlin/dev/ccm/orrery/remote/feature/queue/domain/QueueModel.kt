package dev.ccm.orrery.remote.feature.queue.domain

import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.menuItemFor

enum class QueuePhase { Ready, Sending, PendingUndo, Snoozed, Sent, Stale, Gone, Unsure }

data class QueuePane(
    val key: String,
    val kind: String,
    val title: String,
    val asked: Boolean,
    val snoozed: Boolean,
    val agent: String? = null,
    val waitText: String? = null,
    val question: String? = null,
    val menu: RemoteMenu? = null,
    val inboxSinceMillis: Long? = null,
    val sessionId: String? = null,
) {
    val isTerm: Boolean get() = kind == "term"
    val isAgent: Boolean get() = isTerm && (agent == "claude" || agent == "codex")
}

data class QueueTab(val key: String, val name: String, val panes: List<QueuePane>)

data class QueueWorkspace(val tabs: List<QueueTab>) {
    val panes: List<QueuePane> get() = tabs.flatMap { it.panes }

    companion object {
        val Empty = QueueWorkspace(emptyList())
    }
}

fun isQueueCandidate(pane: QueuePane): Boolean = pane.isTerm && pane.asked && !pane.snoozed

fun queueCount(workspace: QueueWorkspace): Int = workspace.panes.count(::isQueueCandidate)

fun queueSince(pane: QueuePane): Long? = pane.inboxSinceMillis ?: pane.menu?.sinceMillis

fun queueSignature(pane: QueuePane): String {
    val menu = pane.menu
    if (menu != null) return "m:${menu.sig}"
    val since = queueSince(pane) ?: 0L
    return "q:$since|${pane.question ?: pane.waitText ?: ""}"
}

fun queueChoices(pane: QueuePane): List<RemoteMenuItem> {
    val menu = pane.menu ?: return emptyList()
    return menu.items.filter { menuItemFor(menu, menu.sig, it.index) != null }
}

data class QueueNudgeCounts(val others: Int, val mine: Boolean) {
    val total: Int get() = others + if (mine) 1 else 0
    val visible: Boolean get() = others >= 1 && total >= 2
}

fun queueNudgeCounts(workspace: QueueWorkspace, paneKey: String): QueueNudgeCounts {
    var others = 0
    var mine = false
    for (pane in workspace.panes) {
        if (!isQueueCandidate(pane)) continue
        if (pane.key == paneKey) mine = true else others++
    }
    return QueueNudgeCounts(others, mine)
}

package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.role.isShellText

enum class OutboxState { Sending, Sent, Unsent }

data class OutboxItem(
    val id: Int,
    val text: String,
    val seen: Set<String>,
    val authed: Boolean = false,
    val authRetried: Boolean = false,
    val state: OutboxState = OutboxState.Sending,
    val error: String? = null,
)

const val NEEDS_AUTH = "needsAuth"

fun dropEchoed(outbox: List<OutboxItem>, items: List<ChatItem>): List<OutboxItem> {
    if (outbox.isEmpty()) return outbox
    val mine = items.filterIsInstance<ChatMe>()
    val used = HashSet<String>()
    return outbox.filterNot { out ->
        if (out.state != OutboxState.Sent) return@filterNot false
        val echo = mine.firstOrNull { me -> me.id !in used && me.id !in out.seen && me.text.trim() == out.text }
        if (echo != null) used += echo.id
        echo != null
    }
}

fun seenIds(items: List<ChatItem>): Set<String> = items.filterIsInstance<ChatMe>().mapTo(HashSet()) { it.id }

fun shellBlocked(role: DeviceRole, text: String): Boolean = isShellText(text) && !role.canFull

fun sendable(raw: String): String? = raw.trim().takeIf { it.isNotEmpty() }

package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.feature.chat.domain.ChatAi
import dev.ccm.orrery.remote.feature.chat.domain.ChatFiles
import dev.ccm.orrery.remote.feature.chat.domain.ChatItem
import dev.ccm.orrery.remote.feature.chat.domain.ChatMe
import dev.ccm.orrery.remote.feature.chat.domain.ChatSys
import dev.ccm.orrery.remote.feature.chat.domain.ChatTools
import dev.ccm.orrery.remote.feature.chat.domain.MdBlock
import dev.ccm.orrery.remote.feature.chat.domain.parseMarkdown

sealed interface ChatEntry {
    val key: String
    val type: Int
    val rev: Long

    data class Me(val item: ChatMe) : ChatEntry {
        override val key get() = "chat-${item.id}"
        override val type get() = 0
        override val rev get() = item.rev
    }

    data class Ai(val item: ChatAi, val blocks: List<MdBlock>) : ChatEntry {
        override val key get() = "chat-${item.id}"
        override val type get() = 1
        override val rev get() = item.rev
    }

    data class Tools(val item: ChatTools) : ChatEntry {
        override val key get() = "chat-${item.id}"
        override val type get() = 2
        override val rev get() = item.rev
    }

    data class Files(val item: ChatFiles) : ChatEntry {
        override val key get() = "chat-${item.id}"
        override val type get() = 3
        override val rev get() = item.rev
    }

    data class Sys(val item: ChatSys) : ChatEntry {
        override val key get() = "chat-${item.id}"
        override val type get() = 4
        override val rev get() = item.rev
    }
}

class ChatEntryCache {
    private val byId = HashMap<String, Pair<ChatItem, ChatEntry>>()

    fun entries(items: List<ChatItem>): List<ChatEntry> {
        val out = ArrayList<ChatEntry>(items.size)
        for (item in items) {
            val hit = byId[item.id]
            if (hit != null && (hit.first === item || hit.first == item)) {
                out += hit.second
                continue
            }
            val entry = build(item)
            byId[item.id] = item to entry
            out += entry
        }
        if (byId.size > items.size + SLACK) {
            val live = items.mapTo(HashSet()) { it.id }
            byId.keys.retainAll(live)
        }
        return out
    }

    private fun build(item: ChatItem): ChatEntry = when (item) {
        is ChatMe -> ChatEntry.Me(item)
        is ChatAi -> ChatEntry.Ai(item, parseMarkdown(item.text))
        is ChatTools -> ChatEntry.Tools(item)
        is ChatFiles -> ChatEntry.Files(item)
        is ChatSys -> ChatEntry.Sys(item)
    }

    private companion object {
        const val SLACK = 64
    }
}

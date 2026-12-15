package dev.ccm.orrery.remote.feature.chat.domain

data class ChatLogStep(val log: ChatLog, val changed: Boolean)

class ChatLog private constructor(
    val paneKey: String,
    val gen: String?,
    val older: Long?,
    val stale: Boolean,
    private val byId: Map<String, ChatItem>,
) {
    constructor(paneKey: String) : this(paneKey, null, null, false, emptyMap())

    val items: List<ChatItem> by lazy(LazyThreadSafetyMode.PUBLICATION) {
        byId.values.sortedWith(compareBy<ChatItem> { it.seq }.thenBy { it.id })
    }

    val view: List<ChatItem> by lazy(LazyThreadSafetyMode.PUBLICATION) {
        val out = ArrayList<ChatItem>(items.size)
        val held = ArrayList<ChatItem>()
        for (item in items) {
            if (item is ChatFiles) {
                held += item
                continue
            }
            if (item is ChatMe) {
                out.addAll(held)
                held.clear()
            }
            out += item
        }
        out.addAll(held)
        out
    }

    val hasOlder: Boolean get() = older != null

    val loaded: Boolean get() = gen != null

    fun addPage(page: ChatPage): ChatLog {
        if (page.paneKey != paneKey) return this
        val fresh = gen != page.gen
        val nextOlder = when {
            fresh -> page.older
            older != null -> page.older.let { next -> if (next == null || next < older) next else older }
            else -> older
        }
        val base = if (fresh) emptyMap() else byId
        return ChatLog(paneKey, page.gen, nextOlder, false, upsert(base, page.items))
    }

    fun apply(event: ChatEvent): ChatLogStep = when (event) {
        is ChatEvent.Items -> when {
            event.paneKey != paneKey -> ChatLogStep(this, false)
            event.gen != gen -> ChatLogStep(ChatLog(paneKey, gen, older, true, byId), false)
            else -> ChatLogStep(ChatLog(paneKey, gen, older, stale, upsert(byId, event.items)), true)
        }
        is ChatEvent.Reset ->
            if (event.paneKey != paneKey || event.gen == gen) {
                ChatLogStep(this, false)
            } else {
                ChatLogStep(ChatLog(paneKey, event.gen, null, true, emptyMap()), true)
            }
    }

    private fun upsert(base: Map<String, ChatItem>, list: List<ChatItem>): Map<String, ChatItem> {
        val next = LinkedHashMap(base)
        for (item in list) {
            val current = next[item.id]
            if (current == null || item.rev >= current.rev) next[item.id] = item
        }
        return next
    }
}

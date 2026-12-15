package dev.ccm.orrery.remote.remote.store

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject

const val CHAT_PROTO = 1
const val CHAT_LAST_ITEMS_MAX = 1000

data class ChatLast(val paneKey: String, val text: String?, val atMillis: Long? = null) {
    companion object {
        fun parse(raw: JsonElement?): ChatLast? {
            val map = raw as? JsonObject ?: return null
            val paneKey = map["paneKey"].asString()
            if (paneKey.isNullOrEmpty()) return null
            val at = map["at"].asWholeLong()
            return ChatLast(paneKey = paneKey, text = map["text"].asString(), atMillis = at?.takeIf { it > 0 })
        }
    }
}

data class ChatLastEvent(val full: Boolean, val items: List<ChatLast>) {
    companion object {
        fun parse(event: JsonObject): ChatLastEvent? {
            if (event["t"].asString() != "chat.last") return null
            val raw = event["items"] as? JsonArray
            val items = ArrayList<ChatLast>()
            if (raw != null) {
                for (e in raw) {
                    if (items.size >= CHAT_LAST_ITEMS_MAX) break
                    ChatLast.parse(e)?.let(items::add)
                }
            }
            return ChatLastEvent(event["full"].isTrue(), items)
        }
    }
}

fun nextChatLast(current: Map<String, ChatLast>, event: JsonObject): Map<String, ChatLast>? {
    val parsed = ChatLastEvent.parse(event) ?: return null
    val next = if (parsed.full) LinkedHashMap() else LinkedHashMap(current)
    for (item in parsed.items) {
        if (item.text == null) next.remove(item.paneKey) else next[item.paneKey] = item
    }
    return next
}

fun chatEnabledOf(hello: JsonObject?): Boolean {
    val value = hello?.get("chat").asNumber() ?: return false
    return value >= CHAT_PROTO
}

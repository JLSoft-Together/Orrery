package dev.ccm.orrery.remote.feature.chat.domain

import dev.ccm.orrery.remote.remote.store.asArray
import dev.ccm.orrery.remote.remote.store.asObject
import dev.ccm.orrery.remote.remote.store.asString
import dev.ccm.orrery.remote.remote.store.asWholeLong
import dev.ccm.orrery.remote.remote.store.isTrue
import kotlinx.serialization.json.JsonElement

object ChatLimits {
    const val PROTO = 1
    const val PAGE = 30
    const val PAGE_MAX = 50
    const val WATCH_MAX = 2
    const val ME_MAX = 4000
    const val AI_MAX = 8000
    const val TOOLS_MAX = 30
    const val FILES_MAX = 20
    const val LAST_MAX = 160
    const val ID_MAX = 64
    const val MENU_ITEMS_MAX = 12
}

enum class ChatToolCat { Edit, Run, Read, Search, Web, Agent, Other }

fun chatToolCatOf(value: String?): ChatToolCat = when (value) {
    "edit" -> ChatToolCat.Edit
    "run" -> ChatToolCat.Run
    "read" -> ChatToolCat.Read
    "search" -> ChatToolCat.Search
    "web" -> ChatToolCat.Web
    "agent" -> ChatToolCat.Agent
    else -> ChatToolCat.Other
}

enum class ChatSysKind { Stop, Error, Limit, Compact }

fun chatSysKindOf(value: String?): ChatSysKind? = when (value) {
    "stop" -> ChatSysKind.Stop
    "error" -> ChatSysKind.Error
    "limit" -> ChatSysKind.Limit
    "compact" -> ChatSysKind.Compact
    else -> null
}

private fun count(value: JsonElement?): Long? = value.asWholeLong()?.takeIf { it >= 0 }

private fun okId(value: String?): Boolean = value != null && value.isNotEmpty() && value.length <= ChatLimits.ID_MAX

private fun <T : Any> list(raw: JsonElement?, max: Int, parse: (JsonElement) -> T?): List<T> {
    val array = raw.asArray() ?: return emptyList()
    val out = ArrayList<T>()
    for (element in array) {
        if (out.size >= max) break
        parse(element)?.let(out::add)
    }
    return out
}

data class ChatTool(val tool: String, val cat: ChatToolCat, val target: String? = null, val err: Boolean = false) {
    companion object {
        fun parse(raw: JsonElement?): ChatTool? {
            val obj = raw.asObject() ?: return null
            val tool = obj["tool"].asString()
            if (tool.isNullOrEmpty()) return null
            return ChatTool(tool, chatToolCatOf(obj["cat"].asString()), obj["target"].asString(), obj["err"].isTrue())
        }
    }
}

data class ChatFile(val path: String, val add: Int? = null, val del: Int? = null, val outside: Boolean = false) {
    companion object {
        fun parse(raw: JsonElement?): ChatFile? {
            val obj = raw.asObject() ?: return null
            val path = obj["path"].asString()
            if (path.isNullOrEmpty()) return null
            return ChatFile(path, count(obj["add"])?.toInt(), count(obj["del"])?.toInt(), obj["out"].isTrue())
        }
    }
}

sealed interface ChatItem {
    val id: String
    val seq: Long
    val rev: Long
    val atMillis: Long?

    companion object {
        fun parse(raw: JsonElement?): ChatItem? {
            val obj = raw.asObject() ?: return null
            val id = obj["id"].asString()
            val seq = count(obj["seq"])
            if (!okId(id) || seq == null) return null
            val rev = count(obj["rev"]) ?: 0L
            val at = obj["at"].asWholeLong()?.takeIf { it > 0 }
            return when (obj["k"].asString()) {
                "me" -> obj["text"].asString()?.let { ChatMe(id!!, seq, rev, at, it, obj["cut"].isTrue()) }
                "ai" -> obj["text"].asString()?.let { ChatAi(id!!, seq, rev, at, it, obj["cut"].isTrue()) }
                "tools" -> parseTools(obj, id!!, seq, rev, at)
                "files" -> obj["root"].asString()?.let {
                    ChatFiles(id!!, seq, rev, at, it, list(obj["files"], ChatLimits.FILES_MAX, ChatFile::parse), count(obj["more"])?.toInt() ?: 0)
                }
                "sys" -> chatSysKindOf(obj["kind"].asString())?.let { ChatSys(id!!, seq, rev, at, it, obj["text"].asString()) }
                else -> null
            }
        }

        private fun parseTools(obj: kotlinx.serialization.json.JsonObject, id: String, seq: Long, rev: Long, at: Long?): ChatTools {
            val sum = LinkedHashMap<ChatToolCat, Int>()
            val rawSum = obj["sum"].asObject()
            if (rawSum != null) {
                for ((key, value) in rawSum) {
                    val n = count(value)?.toInt()
                    if (n == null || n == 0) continue
                    val cat = chatToolCatOf(key)
                    sum[cat] = (sum[cat] ?: 0) + n
                }
            }
            return ChatTools(id, seq, rev, at, sum, list(obj["items"], ChatLimits.TOOLS_MAX, ChatTool::parse), count(obj["more"])?.toInt() ?: 0)
        }
    }
}

data class ChatMe(
    override val id: String,
    override val seq: Long,
    override val rev: Long,
    override val atMillis: Long?,
    val text: String,
    val cut: Boolean = false,
) : ChatItem

data class ChatAi(
    override val id: String,
    override val seq: Long,
    override val rev: Long,
    override val atMillis: Long?,
    val text: String,
    val cut: Boolean = false,
) : ChatItem

data class ChatTools(
    override val id: String,
    override val seq: Long,
    override val rev: Long,
    override val atMillis: Long?,
    val sum: Map<ChatToolCat, Int>,
    val items: List<ChatTool>,
    val more: Int = 0,
) : ChatItem

data class ChatFiles(
    override val id: String,
    override val seq: Long,
    override val rev: Long,
    override val atMillis: Long?,
    val root: String,
    val files: List<ChatFile>,
    val more: Int = 0,
) : ChatItem {
    val added: Int get() = files.sumOf { it.add ?: 0 }
    val removed: Int get() = files.sumOf { it.del ?: 0 }
}

data class ChatSys(
    override val id: String,
    override val seq: Long,
    override val rev: Long,
    override val atMillis: Long?,
    val kind: ChatSysKind,
    val text: String? = null,
) : ChatItem

enum class ChatAgent { Claude, Codex }

data class ChatPage(val paneKey: String, val agent: ChatAgent, val gen: String, val items: List<ChatItem>, val older: Long?) {
    companion object {
        fun parse(raw: JsonElement?): ChatPage? {
            val obj = raw.asObject() ?: return null
            val paneKey = obj["paneKey"].asString()
            val gen = obj["gen"].asString()
            if (paneKey == null || gen == null) return null
            return ChatPage(
                paneKey = paneKey,
                agent = if (obj["agent"].asString() == "codex") ChatAgent.Codex else ChatAgent.Claude,
                gen = gen,
                items = list(obj["items"], ChatLimits.PAGE_MAX * 4, ChatItem::parse),
                older = count(obj["older"]),
            )
        }
    }
}

sealed interface ChatEvent {
    data class Items(val paneKey: String, val gen: String, val items: List<ChatItem>) : ChatEvent

    data class Reset(val paneKey: String, val gen: String) : ChatEvent

    companion object {
        fun parse(raw: JsonElement?): ChatEvent? {
            val obj = raw.asObject() ?: return null
            return when (obj["t"].asString()) {
                "chat.items" -> {
                    val paneKey = obj["paneKey"].asString()
                    val gen = obj["gen"].asString()
                    if (paneKey == null || gen == null) null else Items(paneKey, gen, list(obj["items"], 1000, ChatItem::parse))
                }
                "chat.reset" -> {
                    val paneKey = obj["paneKey"].asString()
                    val gen = obj["gen"].asString()
                    if (paneKey == null || gen == null) null else Reset(paneKey, gen)
                }
                else -> null
            }
        }
    }
}

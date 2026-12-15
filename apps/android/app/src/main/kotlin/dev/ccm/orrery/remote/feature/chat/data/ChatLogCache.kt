package dev.ccm.orrery.remote.feature.chat.data

import dev.ccm.orrery.remote.feature.chat.domain.ChatLog

class ChatLogCache(private val max: Int = MAX_LOGS) {
    private val logs = LinkedHashMap<String, ChatLog>()

    @Synchronized
    fun take(key: String, paneKey: String): ChatLog = logs.remove(key) ?: ChatLog(paneKey)

    @Synchronized
    fun keep(key: String, log: ChatLog) {
        if (!log.loaded) return
        logs.remove(key)
        logs[key] = log
        while (logs.size > max) logs.remove(logs.keys.first())
    }

    @Synchronized
    fun clear() = logs.clear()

    private companion object {
        const val MAX_LOGS = 8
    }
}

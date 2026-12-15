package dev.ccm.orrery.remote.core.draft

import java.util.concurrent.ConcurrentHashMap

class ChatDrafts {
    private val drafts = ConcurrentHashMap<String, String>()

    fun put(machineId: String, paneKey: String, text: String) {
        drafts[key(machineId, paneKey)] = text
    }

    fun take(machineId: String, paneKey: String): String? = drafts.remove(key(machineId, paneKey))

    fun peek(machineId: String, paneKey: String): String? = drafts[key(machineId, paneKey)]

    private fun key(machineId: String, paneKey: String) = "$machineId\u0000$paneKey"
}

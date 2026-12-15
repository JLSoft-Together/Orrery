package dev.ccm.orrery.remote.feature.media.domain

import dev.ccm.orrery.remote.core.secret.SecureKv

const val ONLINE_SPEECH_KEY = "media.onlineSpeech"
const val IGNORE_ASKED_KEY = "media.inboxIgnoreAsked"
const val IGNORE_ASKED_MAX = 64

class MediaPrefs(private val kv: SecureKv) {
    suspend fun onlineSpeechAllowed(): Boolean = kv.read(ONLINE_SPEECH_KEY) == "on"

    suspend fun allowOnlineSpeech() = kv.write(ONLINE_SPEECH_KEY, "on")

    suspend fun ignoreAsked(root: String): Boolean = kv.read(IGNORE_ASKED_KEY)?.split("\n")?.contains(norm(root)) == true

    suspend fun markIgnoreAsked(root: String) {
        val raw = kv.read(IGNORE_ASKED_KEY)
        val list = if (raw.isNullOrEmpty()) mutableListOf() else raw.split("\n").toMutableList()
        val key = norm(root)
        if (key in list) return
        list += key
        val kept = if (list.size > IGNORE_ASKED_MAX) list.subList(list.size - IGNORE_ASKED_MAX, list.size) else list
        kv.write(IGNORE_ASKED_KEY, kept.joinToString("\n"))
    }

    private fun norm(root: String): String = root.replace('\\', '/').replace(Regex("/+$"), "").lowercase()
}

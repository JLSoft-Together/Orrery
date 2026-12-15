package dev.ccm.orrery.remote.feature.media.domain

import kotlin.coroutines.cancellation.CancellationException

const val SPEECH_LOCALE_PROBE_MS = 2_000L
const val SPEECH_MAX_MS = 60_000L
const val SPEECH_PAUSE_MS = 6_000L
const val ON_DEVICE_SDK = 33

interface SpeechEngine {
    suspend fun init(onError: (String) -> Unit, onStatus: (String) -> Unit): Boolean

    suspend fun hasPermission(): Boolean

    suspend fun offlineFor(localeId: String): Boolean

    suspend fun listen(localeId: String, onDevice: Boolean, onResult: (words: String, done: Boolean) -> Unit)

    suspend fun stop()

    suspend fun cancel()
}

enum class DictationFail { Denied, Unavailable, OnlineRefused, Failed }

fun speechLanguage(localeId: String): String = localeId.split(Regex("[-_]")).first().lowercase()

fun speechLocaleFor(languageCode: String): String = when (languageCode) {
    "vi" -> "vi_VN"
    "en" -> "en_US"
    else -> languageCode
}

fun joinDictated(base: String, words: String): String {
    val spoken = words.trim()
    if (spoken.isEmpty()) return base
    if (base.isEmpty()) return spoken
    val gap = if (base.endsWith(" ") || base.endsWith("\n")) "" else " "
    return "$base$gap$spoken"
}

class Dictation(private val engine: SpeechEngine, private val prefs: MediaPrefs) {
    var listening: Boolean = false
        private set
    private var starting = false
    private var cancelRequested = false
    private var onEnd: (() -> Unit)? = null

    suspend fun start(
        localeId: String,
        askOnline: suspend () -> Boolean,
        onText: (words: String, done: Boolean) -> Unit,
        onEnd: (() -> Unit)? = null,
    ): DictationFail? {
        if (listening || starting) return null
        starting = true
        cancelRequested = false
        try {
            val ok = engine.init(onError = { finish() }, onStatus = { if (it == "done" || it == "notListening") finish() })
            if (cancelRequested) return null
            if (!ok) return if (engine.hasPermission()) DictationFail.Unavailable else DictationFail.Denied
            val offline = engine.offlineFor(localeId)
            if (cancelRequested) return null
            if (!offline && !prefs.onlineSpeechAllowed()) {
                if (cancelRequested) return null
                if (!askOnline()) return DictationFail.OnlineRefused
                if (cancelRequested) return null
                prefs.allowOnlineSpeech()
            }
            if (cancelRequested) return null
            this.onEnd = onEnd
            listening = true
            engine.listen(localeId, offline, onText)
            return null
        } catch (error: CancellationException) {
            listening = false
            this.onEnd = null
            throw error
        } catch (error: Exception) {
            listening = false
            this.onEnd = null
            return DictationFail.Failed
        } finally {
            starting = false
        }
    }

    suspend fun stop() {
        if (!listening) return
        try {
            engine.stop()
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            cancelQuietly()
        }
        finish()
    }

    suspend fun cancel() {
        if (!listening && !starting) return
        if (starting && !listening) {
            cancelRequested = true
            return
        }
        cancelQuietly()
        finish()
    }

    private suspend fun cancelQuietly() {
        try {
            engine.cancel()
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return
        }
    }

    private fun finish() {
        if (!listening) return
        listening = false
        val end = onEnd
        onEnd = null
        end?.invoke()
    }
}

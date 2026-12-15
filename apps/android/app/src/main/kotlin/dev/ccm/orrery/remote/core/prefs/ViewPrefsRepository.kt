package dev.ccm.orrery.remote.core.prefs

import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.updateAndGet
import kotlinx.coroutines.launch

class ViewPrefsRepository(private val store: ViewPrefsStore, scope: CoroutineScope) {
    private val state = MutableStateFlow(ViewPrefs())
    private val touched = AtomicBoolean(false)
    private val saves = Channel<ViewPrefs>(Channel.CONFLATED)

    val prefs: StateFlow<ViewPrefs> = state.asStateFlow()

    init {
        scope.launch {
            val loaded = store.load()
            if (!touched.get()) state.value = loaded
        }
        scope.launch {
            for (next in saves) store.save(next)
        }
    }

    fun toggleMonitor() = update { it.copy(monitor = it.monitor.flipped()) }

    fun toggleWorkspace() = update { it.copy(workspace = it.workspace.flipped()) }

    fun setLanguage(value: String) = update { it.copy(language = value) }

    fun setTheme(value: String) = update { it.copy(theme = value) }

    fun setFollowDesktop(value: Boolean) = update { it.copy(followDesktop = value) }

    fun setTerminalFont(paneKey: String, font: Float?) = update { prefs ->
        val next = LinkedHashMap(prefs.termFonts)
        next.remove(paneKey)
        if (font != null && font.isFinite() && font > 0f) next[paneKey] = font
        while (next.size > ViewPrefs.MAX_TERM_FONTS) next.remove(next.keys.first())
        prefs.copy(termFonts = next)
    }

    private fun update(change: (ViewPrefs) -> ViewPrefs) {
        touched.set(true)
        val next = state.updateAndGet(change)
        saves.trySend(next)
    }
}

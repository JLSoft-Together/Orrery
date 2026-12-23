package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.actions.api.DangerController
import dev.ccm.orrery.remote.feature.terminal.api.TerminalActions
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSession
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSessions
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysConfig
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysStore
import dev.ccm.orrery.remote.feature.terminal.domain.NoExtraKeysStore
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.PaneKeyKind
import dev.ccm.orrery.remote.feature.terminal.domain.ReadDoc
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalFontPrefs
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalKeys
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalStatus
import dev.ccm.orrery.remote.feature.terminal.domain.TermKey
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

enum class InputHint { Ready, ViewOnly, NeedFull, Offline }

data class TerminalUiState(
    val context: PaneContext,
    val attached: Boolean = false,
    val status: TerminalStatus = TerminalStatus(DEFAULT_COLS, DEFAULT_ROWS),
    val attachError: String? = null,
    val typing: Boolean = false,
    val direct: Boolean = false,
    val mods: StickyMods = StickyMods(),
    val savedFont: Float? = null,
    val read: ReadDoc? = null,
    val actionError: String? = null,
    val clearTick: Int = 0,
    val keys: List<ExtraKey> = ExtraKey.SCROLLING,
) {
    val keyKind: PaneKeyKind
        get() = PaneKeyKind.of(context.pane.agent)

    val error: String?
        get() = attachError ?: status.error

    val canType: Boolean
        get() = attached && context.role.canFull

    val inputEnabled: Boolean
        get() = canType && !status.exited

    val inputHint: InputHint
        get() = when {
            inputEnabled -> InputHint.Ready
            !context.role.canChat -> InputHint.ViewOnly
            !context.role.canFull -> InputHint.NeedFull
            else -> InputHint.Offline
        }

    companion object {
        const val DEFAULT_COLS = 80
        const val DEFAULT_ROWS = 24
    }
}

class TerminalPaneViewModel(
    private val machineId: String,
    private val paneKey: String,
    initialSessionId: String?,
    contexts: Flow<PaneContext>,
    private val sessions: TerminalSessions,
    private val actions: TerminalActions,
    private val fonts: TerminalFontPrefs,
    private val cachedTail: () -> ByteArray?,
    private val closeScope: CoroutineScope,
    private val typingHoldMillis: Long = TYPING_HOLD_MILLIS,
    private val keyStore: ExtraKeysStore = NoExtraKeysStore,
    val danger: DangerController = DangerController(),
) : ViewModel() {
    private val mutable = MutableStateFlow(TerminalUiState(PaneContext(TerminalPaneInfo(key = paneKey, sessionId = initialSessionId))))
    val state: StateFlow<TerminalUiState> = mutable.asStateFlow()
    val view = TerminalViewState(TerminalModel(DEFAULT_SIZE.first, DEFAULT_SIZE.second, 1).frame()) { _, _ -> emptyList() }

    private val guarding = MutableStateFlow(false)

    private var session: TerminalSession? = null
    private var sessionJobs: List<Job> = emptyList()
    private var openJob: Job? = null
    private var typingJob: Job? = null
    private var openedFor: String? = null
    private var woken = false

    init {
        viewModelScope.launch {
            contexts.collect { ctx ->
                mutable.update { it.copy(context = ctx) }
                val sid = ctx.pane.sessionId
                if (ctx.pane.canAttach && sid != openedFor) attach(sid!!)
                wakeIfParked(ctx)
            }
        }
        viewModelScope.launch { fonts.observe(paneKey).collect { f -> mutable.update { it.copy(savedFont = f) } } }
        viewModelScope.launch {
            mutable.map { it.keyKind }.distinctUntilChanged().flatMapLatest { kind -> keyStore.observe(kind).map { kind to it } }.collect { (kind, saved) ->
                mutable.update { it.copy(keys = ExtraKeysConfig.resolve(kind, saved)) }
            }
        }
    }

    private fun wakeIfParked(ctx: PaneContext) {
        if (!ctx.pane.isParked) woken = false
        if (!ctx.pane.isParked || woken || !ctx.online || !ctx.role.canChat) return
        woken = true
        viewModelScope.launch {
            try {
                actions.wake(machineId, paneKey)
            } catch (e: RemoteCommandException) {
                if (e.code != "notFound") mutable.update { it.copy(attachError = e.code) }
            }
        }
    }

    fun saveKeys(keys: List<ExtraKey>) = keyStore.write(mutable.value.keyKind, keys)

    fun resetKeys() = keyStore.write(mutable.value.keyKind, null)

    private fun attach(sessionId: String) {
        val previous = session
        val hadSession = openedFor != null
        openedFor = sessionId
        openJob?.cancel()
        sessionJobs.forEach { it.cancel() }
        session = null
        if (previous != null) closeScope.launch { runCatching { previous.close() } }
        if (hadSession) view.replace(TerminalModel(DEFAULT_SIZE.first, DEFAULT_SIZE.second, 1).frame()) { _, _ -> emptyList() }
        mutable.update { it.copy(attached = false, attachError = null, status = TerminalStatus(it.status.deskCols, it.status.deskRows)) }
        openJob = viewModelScope.launch {
            val desk = mutable.value.status
            val opened = try {
                sessions.open(machineId, sessionId, paneKey, desk.deskCols, desk.deskRows)
            } catch (e: RemoteCommandException) {
                mutable.update { it.copy(attachError = e.code) }
                return@launch
            }
            if (openedFor != sessionId) {
                closeScope.launch { runCatching { opened.close() } }
                return@launch
            }
            bind(opened)
        }
    }

    private fun bind(opened: TerminalSession) {
        session = opened
        view.replace(opened.frames.value, opened::history)
        mutable.update { it.copy(attached = true, attachError = null) }
        sessionJobs = listOf(
            viewModelScope.launch { opened.frames.collect { view.show(it) } },
            viewModelScope.launch { opened.status.collect { s -> mutable.update { it.copy(status = s) } } },
        )
    }

    fun sendText(data: String) {
        val target = session ?: return
        if (data.isEmpty() || !mutable.value.context.role.canFull) return
        val applied = mutable.value.mods.apply(data)
        if (applied.mods != mutable.value.mods) mutable.update { it.copy(mods = applied.mods) }
        target.input(applied.text.toByteArray(Charsets.UTF_8), claim = true)
    }

    fun pressKey(key: ExtraKey) {
        when (key) {
            ExtraKey.Ctrl -> mutable.update { it.copy(mods = it.mods.toggleCtrl()) }
            ExtraKey.Alt -> mutable.update { it.copy(mods = it.mods.toggleAlt()) }
            else -> {
                val literal = key.text
                if (literal != null) {
                    sendText(literal)
                    touchTyping()
                    return
                }
                val code = key.key ?: return
                val taken = mutable.value.mods.take()
                mutable.update { it.copy(mods = taken.mods) }
                val seq = TerminalKeys.encode(code, key.shift, key.ctrl || taken.ctrl, taken.alt, view.frame.applicationCursorKeys)
                raw(seq)
            }
        }
        touchTyping()
    }

    fun hardKey(key: TermKey, shift: Boolean, ctrl: Boolean, alt: Boolean) {
        sendText(TerminalKeys.encode(key, shift, ctrl, alt, view.frame.applicationCursorKeys))
    }

    fun submitLine(value: String): Boolean = guardedLine(value, clearInput = true)

    fun sendCommand(value: String): Boolean = guardedLine(value, clearInput = false)

    private fun guardedLine(value: String, clearInput: Boolean): Boolean {
        if (!mutable.value.inputEnabled || value.isBlank()) return false
        if (mutable.value.context.rules.match(value) == null) {
            deliverLine(value)
            return true
        }
        if (!guarding.compareAndSet(false, true)) return false
        viewModelScope.launch {
            try {
                if (danger.check(mutable.value.context.rules, value) == DangerVerdict.Cancelled) return@launch
                if (!mutable.value.inputEnabled) return@launch
                deliverLine(value)
                if (clearInput) mutable.update { it.copy(clearTick = it.clearTick + 1) }
            } finally {
                guarding.value = false
            }
        }
        return false
    }

    private fun deliverLine(value: String) {
        sendText(TerminalKeys.paste(value, view.frame.bracketedPaste))
        sendText("\r")
        touchTyping()
    }

    private fun raw(seq: String) {
        val target = session ?: return
        if (!mutable.value.context.role.canFull) return
        target.input(seq.toByteArray(Charsets.UTF_8), claim = true)
    }

    fun toggleDirect() {
        val next = !mutable.value.direct
        mutable.update { it.copy(direct = next) }
        if (next) beginTyping() else endTypingSoon()
    }

    fun onInputFocus(focused: Boolean) = if (focused) beginTyping() else endTypingSoon()

    fun touchTyping() {
        beginTyping()
        endTypingSoon()
    }

    private fun beginTyping() {
        typingJob?.cancel()
        if (!mutable.value.typing) mutable.update { it.copy(typing = true) }
    }

    private fun endTypingSoon() {
        typingJob?.cancel()
        typingJob = viewModelScope.launch {
            delay(typingHoldMillis)
            if (!mutable.value.direct) mutable.update { it.copy(typing = false) }
        }
    }

    fun sendQueued() {
        if (mutable.value.context.online) session?.sendQueued()
    }

    fun dropQueued() {
        session?.dropQueued()
    }

    fun answer(keys: String) {
        val ctx = mutable.value.context
        if (!ctx.online || !ctx.role.canChat) return
        viewModelScope.launch {
            try {
                actions.sendKeys(machineId, paneKey, keys, ctx.facts.statusSinceMillis ?: 0L)
            } catch (e: RemoteCommandException) {
                mutable.update { it.copy(actionError = e.code) }
            }
        }
    }

    fun clearActionError() = mutable.update { it.copy(actionError = null) }

    fun saveFont(font: Float?) = fonts.write(paneKey, font)

    fun openRead() {
        val raw = session?.tail() ?: cachedTail()
        val doc = if (raw == null) ReadDoc.Empty else ReadDoc.fromBytes(raw, cols = mutable.value.status.deskCols)
        mutable.update { it.copy(read = doc) }
    }

    fun closeRead() = mutable.update { it.copy(read = null) }

    override fun onCleared() {
        val last = session
        session = null
        if (last != null) closeScope.launch { runCatching { last.close() } }
    }

    companion object {
        const val TYPING_HOLD_MILLIS = 8_000L
        val DEFAULT_SIZE = TerminalUiState.DEFAULT_COLS to TerminalUiState.DEFAULT_ROWS
    }
}

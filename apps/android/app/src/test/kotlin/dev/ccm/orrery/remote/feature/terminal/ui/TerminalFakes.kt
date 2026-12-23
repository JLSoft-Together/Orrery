package dev.ccm.orrery.remote.feature.terminal.ui

import dev.ccm.orrery.remote.feature.terminal.api.TerminalActions
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSession
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSessions
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalFontPrefs
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalStatus
import dev.ccm.orrery.remote.feature.terminal.engine.FrozenRow
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalFrame
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map

class FakeSession(override val paneKey: String, val sessionId: String, cols: Int = 80, rows: Int = 24) : TerminalSession {
    val model = TerminalModel(cols, rows, 500)
    override val machineId: String = "m1"
    val frameFlow = MutableStateFlow(model.frame())
    val statusFlow = MutableStateFlow(TerminalStatus(cols, rows))
    override val frames: StateFlow<TerminalFrame> = frameFlow
    override val status: StateFlow<TerminalStatus> = statusFlow
    val inputs = ArrayList<Pair<String, Boolean>>()
    var tailBytes = ByteArray(0)
    var queuedSends = 0
    var drops = 0
    var closed = false
    var echo = false

    override fun history(from: Int, toExclusive: Int): List<FrozenRow> = model.history(from, toExclusive)

    override fun tail(): ByteArray = tailBytes

    override fun input(bytes: ByteArray, claim: Boolean) {
        inputs += String(bytes, Charsets.UTF_8) to claim
        if (echo) write(String(bytes, Charsets.UTF_8))
    }

    fun write(text: String) {
        model.append(text.toByteArray(Charsets.UTF_8))
        frameFlow.value = model.frame()
    }

    fun event(update: (TerminalStatus) -> TerminalStatus) {
        statusFlow.value = update(statusFlow.value)
    }

    val sent: String
        get() = inputs.joinToString("") { it.first }

    override fun sendQueued(): Boolean {
        queuedSends++
        return true
    }

    override fun dropQueued() {
        drops++
    }

    override suspend fun close() {
        closed = true
    }
}

class FakeSessions(var error: String? = null) : TerminalSessions {
    val opened = ArrayList<FakeSession>()

    override suspend fun open(machineId: String, sessionId: String, paneKey: String, cols: Int, rows: Int): TerminalSession {
        error?.let { throw RemoteCommandException(it) }
        return FakeSession(paneKey, sessionId, cols, rows).also { opened += it }
    }
}

class FakeActions : TerminalActions {
    val keys = ArrayList<Triple<String, String, Long>>()
    val menus = ArrayList<Triple<String, String, Int>>()
    var fail: String? = null

    override suspend fun sendKeys(machineId: String, paneKey: String, keys: String, since: Long) {
        fail?.let { throw RemoteCommandException(it) }
        this.keys += Triple(paneKey, keys, since)
    }

    val woken = ArrayList<String>()

    override suspend fun wake(machineId: String, paneKey: String) {
        woken += paneKey
    }

    override suspend fun sendMenuChoice(machineId: String, paneKey: String, sig: String, index: Int) {
        menus += Triple(paneKey, sig, index)
    }
}

class FakeFonts(initial: Map<String, Float> = emptyMap()) : TerminalFontPrefs {
    val data = MutableStateFlow(initial)
    val writes = ArrayList<Pair<String, Float?>>()

    override fun observe(paneKey: String): Flow<Float?> = data.map { it[paneKey] }

    override fun write(paneKey: String, font: Float?) {
        writes += paneKey to font
        data.value = if (font == null) data.value - paneKey else data.value + (paneKey to font)
    }
}

val READY = LinkState(status = LinkStatus.Ready)

fun pane(key: String = "a", rail: String = "idle", sessionId: String? = "s1", kind: String = "term", title: String = "agent", waitText: String? = null) =
    TerminalPaneInfo(key = key, kind = kind, title = title, rail = rail, sessionId = sessionId, terminalId = "t-$key", agent = "claude", waitText = waitText)

fun ctx(p: TerminalPaneInfo = pane(), link: LinkState = READY) = PaneContext(p, link = link)

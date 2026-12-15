package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalSession
import dev.ccm.orrery.remote.feature.terminal.domain.PtyItem
import dev.ccm.orrery.remote.feature.terminal.domain.PtySnapshot
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalStatus
import dev.ccm.orrery.remote.feature.terminal.engine.FrozenRow
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalFrame
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

class PaneTerminal(
    private val streams: PtyStreams,
    val attachment: PtyAttachment,
    private val model: TerminalModel,
    scope: CoroutineScope,
    parse: CoroutineDispatcher,
    private val batchBytes: Int = BATCH_BYTES,
) : TerminalSession {
    private val frameFlow = MutableStateFlow(model.frame())
    private val statusFlow = MutableStateFlow(TerminalStatus(attachment.cols, attachment.rows))
    private val pump = scope.launch(parse) { run() }

    override val machineId: String
        get() = streams.machineId

    override val paneKey: String
        get() = attachment.paneKey

    override val frames: StateFlow<TerminalFrame> = frameFlow.asStateFlow()

    override val status: StateFlow<TerminalStatus> = statusFlow.asStateFlow()

    override fun history(from: Int, toExclusive: Int): List<FrozenRow> = model.history(from, toExclusive)

    override fun tail(): ByteArray = attachment.tail

    override fun input(bytes: ByteArray, claim: Boolean) = streams.input(attachment, bytes, claim)

    override fun sendQueued(): Boolean = streams.sendQueued(attachment)

    override fun dropQueued() = streams.dropQueued(attachment)

    override suspend fun close() {
        pump.cancel()
        streams.detach(attachment)
    }

    private suspend fun run() {
        val feed = attachment.feed
        while (true) {
            val first = feed.receiveCatching().getOrNull() ?: break
            var budget = batchBytes - handle(first)
            while (budget > 0) {
                val next = feed.tryReceive().getOrNull() ?: break
                budget -= handle(next)
            }
            frameFlow.value = model.frame()
        }
    }

    private fun handle(item: PtyItem): Int = when (item) {
        is PtyItem.Output -> {
            model.append(item.bytes)
            item.bytes.size
        }
        is PtyItem.Event -> onEvent(item)
    }

    private fun onEvent(item: PtyItem.Event): Int {
        val event = item.event
        statusFlow.update { it.on(event) }
        val desk = statusFlow.value
        return when (item.type) {
            "pty.ready" -> {
                model.resetForReady()
                model.fit(desk.deskCols, desk.deskRows)
                0
            }
            "pty.resized" -> {
                model.fit(desk.deskCols, desk.deskRows)
                0
            }
            "pty.snapshot" -> {
                val snap = PtySnapshot.parse(event) ?: return 0
                val data = snap.data.toByteArray(Charsets.UTF_8)
                model.applySnapshot(snap.columns, snap.rows, data)
                data.size
            }
            else -> 0
        }
    }

    companion object {
        const val BATCH_BYTES = 256 * 1024
    }
}

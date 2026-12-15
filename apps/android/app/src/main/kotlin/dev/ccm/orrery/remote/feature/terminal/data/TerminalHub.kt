package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.feature.terminal.api.TerminalLimits
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSession
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSessions
import dev.ccm.orrery.remote.feature.terminal.engine.TerminalModel
import dev.ccm.orrery.remote.remote.host.MachineBundle
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope

class TerminalHub(
    private val bundles: (String) -> MachineBundle,
    private val scope: CoroutineScope,
    private val parseDispatcher: () -> CoroutineDispatcher,
    private val scrollback: Int = TerminalLimits.SCROLLBACK_ROWS,
) : TerminalSessions {
    override suspend fun open(machineId: String, sessionId: String, paneKey: String, cols: Int, rows: Int): TerminalSession {
        val bundle = bundles(machineId)
        val streams = bundle.pty as? PtyStreams ?: throw RemoteCommandException("offline")
        val attachment = streams.attach(sessionId, cols, rows, paneKey, bundle.store.cachedTails[paneKey])
        return PaneTerminal(streams, attachment, TerminalModel(cols, rows, scrollback), scope, parseDispatcher())
    }
}

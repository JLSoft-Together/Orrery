package dev.ccm.orrery.remote.feature.terminal.di

import dev.ccm.orrery.remote.feature.terminal.api.TerminalActions
import dev.ccm.orrery.remote.feature.terminal.api.TerminalSessions
import dev.ccm.orrery.remote.feature.terminal.data.PaneSource
import dev.ccm.orrery.remote.feature.terminal.data.PtyStreams
import dev.ccm.orrery.remote.feature.terminal.data.RemoteTerminalActions
import dev.ccm.orrery.remote.feature.terminal.data.TerminalHub
import dev.ccm.orrery.remote.remote.command.MachineCommands
import dev.ccm.orrery.remote.remote.host.MachineBundle
import dev.ccm.orrery.remote.remote.host.PtyFactory
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers

class TerminalModule(
    bundles: (String) -> MachineBundle,
    val scope: CoroutineScope,
    commands: (String) -> MachineCommands,
    parsePool: CoroutineDispatcher = Dispatchers.Default,
) {
    val ptyFactory: PtyFactory = { connection, child -> PtyStreams(connection, child) }
    val sessions: TerminalSessions = TerminalHub(bundles, scope, { parsePool.limitedParallelism(1) })
    val panes: PaneSource = PaneSource(bundles)
    val actions: TerminalActions = RemoteTerminalActions(commands)
}

package dev.ccm.orrery.remote.feature.terminal.domain

import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.Flow

data class PaneContext(
    val pane: TerminalPaneInfo,
    val facts: TerminalPaneFacts = TerminalPaneFacts.None,
    val link: LinkState = LinkState(),
    val role: DeviceRole = DeviceRole.Full,
    val rules: DangerRules = DangerRules.None,
) {
    val online: Boolean
        get() = link.isReady
}

interface TerminalFontPrefs {
    fun observe(paneKey: String): Flow<Float?>

    fun write(paneKey: String, font: Float?)
}

interface ExtraKeysStore {
    fun observe(kind: PaneKeyKind): Flow<List<String>?>

    fun write(kind: PaneKeyKind, keys: List<ExtraKey>?)
}

object NoExtraKeysStore : ExtraKeysStore {
    override fun observe(kind: PaneKeyKind): Flow<List<String>?> = kotlinx.coroutines.flow.flowOf(null)

    override fun write(kind: PaneKeyKind, keys: List<ExtraKey>?) = Unit
}

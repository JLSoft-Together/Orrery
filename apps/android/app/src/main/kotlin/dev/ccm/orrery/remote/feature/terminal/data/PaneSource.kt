package dev.ccm.orrery.remote.feature.terminal.data

import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.terminal.domain.PaneContext
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalFontPrefs
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneFacts
import dev.ccm.orrery.remote.feature.terminal.domain.TerminalPaneInfo
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.host.MachineBundle
import kotlinx.serialization.json.JsonObject
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.map

class PaneSource(private val bundles: (String) -> MachineBundle) {
    fun context(machineId: String, paneKey: String, sessionId: String?): Flow<PaneContext> {
        val bundle = bundles(machineId)
        val fallback = TerminalPaneInfo(key = paneKey, sessionId = sessionId)
        var lastHello: JsonObject? = null
        var lastRules = DangerRules.None
        return combine(bundle.store.view, bundle.connection.states) { view, link ->
            val pane = TerminalPaneInfo.find(view.workspace, paneKey) ?: fallback
            if (view.hello !== lastHello) {
                lastHello = view.hello
                lastRules = DangerRules.fromHello(view.hello)
            }
            PaneContext(pane, TerminalPaneFacts.of(view.snapshot, pane.terminalId), link, view.role, lastRules)
        }.distinctUntilChanged()
    }

    fun cachedTail(machineId: String, paneKey: String): ByteArray? = bundles(machineId).store.cachedTails[paneKey]
}

class ViewPrefsFontPrefs(private val prefs: ViewPrefsRepository) : TerminalFontPrefs {
    override fun observe(paneKey: String): Flow<Float?> = prefs.prefs.map { it.termFonts[paneKey] }.distinctUntilChanged()

    override fun write(paneKey: String, font: Float?) = prefs.setTerminalFont(paneKey, font)
}

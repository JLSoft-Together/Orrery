package dev.ccm.orrery.remote.feature.monitor.domain

import dev.ccm.orrery.remote.core.prefs.ViewMode
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.SizeLimit
import dev.ccm.orrery.remote.remote.store.SnapshotTrim

data class RenameTarget(val terminalId: String, val alias: String?)

data class MonitorScreenState(
    val machineName: String = "",
    val link: LinkState = LinkState(),
    val latencyMs: Int? = null,
    val mode: ViewMode = ViewMode.Primary,
    val filter: MonitorFilter = MonitorFilter.All,
    val limit: SizeLimit? = null,
    val trimmed: SnapshotTrim? = null,
    val sessions: List<MonitorSession>? = null,
    val counts: Map<MonitorFilter, Int> = emptyMap(),
    val renaming: RenameTarget? = null,
    val loadFailed: Boolean = false,
    val external: Set<String> = emptySet(),
    val canAdopt: Boolean = false,
) {
    fun adoptable(terminalId: String): Boolean = canAdopt && terminalId in external

    val shown: List<MonitorSession>
        get() = sessions.orEmpty().filter { matchesFilter(filter, it) }
}

fun isAwaitingFirstSnapshot(input: MonitorInput): Boolean =
    input.snapshot == null && input.limit == null && !input.link.isTerminal && input.link.status != LinkStatus.Offline

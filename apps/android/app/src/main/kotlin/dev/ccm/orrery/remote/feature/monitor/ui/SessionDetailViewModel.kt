package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.monitor.domain.ActivityItem
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFeed
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.feature.monitor.domain.RenameTarget
import dev.ccm.orrery.remote.feature.monitor.domain.isAwaitingFirstSnapshot
import dev.ccm.orrery.remote.feature.monitor.domain.parseActivity
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn

data class SessionDetailState(
    val loading: Boolean = true,
    val session: MonitorSession? = null,
    val project: String = "",
    val machineName: String = "",
    val activity: List<ActivityItem> = emptyList(),
    val renaming: RenameTarget? = null,
)

class SessionDetailViewModel(
    private val source: MonitorSource,
    private val terminalId: String,
    dispatcher: CoroutineDispatcher,
) : ViewModel() {
    private val feed = MonitorFeed(source, dispatcher)
    private val rename = RenameFlow(source, viewModelScope)

    val messages: SharedFlow<RenameOutcome> = rename.messages

    val state: StateFlow<SessionDetailState> = combine(feed.parsed, rename.current) { parsed, target ->
        var found: MonitorSession? = null
        var project = ""
        for (p in parsed.projects) {
            for (s in p.sessions) {
                if (s.terminalId == terminalId) {
                    found = s
                    project = p.name
                }
            }
        }
        SessionDetailState(
            loading = found == null && isAwaitingFirstSnapshot(parsed.input),
            session = found,
            project = project,
            machineName = source.machineName,
            activity = if (found == null) emptyList() else parseActivity(parsed.input.snapshot?.get("activity"), terminalId),
            renaming = target,
        )
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MS), SessionDetailState(machineName = source.machineName))

    fun askRename() {
        val s = state.value.session ?: return
        rename.ask(s.terminalId, s.alias)
    }

    fun dismissRename() = rename.dismiss()

    fun submitRename(alias: String) = rename.submit(alias)

    private companion object {
        const val STOP_TIMEOUT_MS = 5_000L
    }
}

package dev.ccm.orrery.remote.feature.monitor.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.monitor.domain.AdoptState
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFeed
import dev.ccm.orrery.remote.feature.monitor.domain.canAdopt
import dev.ccm.orrery.remote.feature.monitor.domain.externalIdsFlow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.onStart
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorFilter
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorScreenState
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSession
import dev.ccm.orrery.remote.feature.monitor.domain.MonitorSource
import dev.ccm.orrery.remote.feature.monitor.domain.RenameOutcome
import dev.ccm.orrery.remote.feature.monitor.domain.filterCounts
import dev.ccm.orrery.remote.feature.monitor.domain.flattenSessions
import dev.ccm.orrery.remote.feature.monitor.domain.isAwaitingFirstSnapshot
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class MonitorViewModel(
    private val source: MonitorSource,
    private val prefs: ViewPrefsRepository,
    dispatcher: CoroutineDispatcher,
    private val loadTimeoutMs: Long = LOAD_TIMEOUT_MS,
) : ViewModel() {
    private val feed = MonitorFeed(source, dispatcher)
    private val filter = MutableStateFlow(MonitorFilter.All)
    private val rename = RenameFlow(source, viewModelScope)
    private val timedOut = MutableStateFlow(false)
    private var timeoutJob: Job? = null

    private val adoptHost = AdoptHost(source.adoptCall, viewModelScope)
    private val adoptInfo = combine(
        externalIdsFlow(source.input, source.role, source.adoptCall).flowOn(dispatcher).onStart { emit(emptySet()) },
        source.role.map(::canAdopt),
    ) { ids, allowed -> ids to allowed }

    val messages: SharedFlow<RenameOutcome> = rename.messages
    val adopt: StateFlow<AdoptState?> = adoptHost.state
    val adoptActions: AdoptActions = adoptHost.actions()

    val state: StateFlow<MonitorScreenState> = combine(
        feed.parsed,
        filter,
        prefs.prefs.map { it.monitor },
        rename.current,
        timedOut,
    ) { parsed, selected, mode, target, late ->
        val input = parsed.input
        val sessions = if (isAwaitingFirstSnapshot(input)) null else flattenSessions(parsed.projects)
        MonitorScreenState(
            machineName = source.machineName,
            link = input.link,
            latencyMs = input.latencyMs,
            mode = mode,
            filter = selected,
            limit = input.limit,
            trimmed = input.trimmed,
            sessions = sessions,
            counts = sessions?.let { filterCounts(it) }.orEmpty(),
            renaming = target,
            loadFailed = sessions == null && late,
        )
    }.combine(adoptInfo) { screen, (ids, allowed) ->
        screen.copy(external = ids, canAdopt = allowed)
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MS), MonitorScreenState(machineName = source.machineName))

    init {
        armTimeout()
    }

    private fun armTimeout() {
        timeoutJob?.cancel()
        timedOut.value = false
        timeoutJob = viewModelScope.launch {
            delay(loadTimeoutMs)
            timedOut.value = true
        }
    }

    fun select(next: MonitorFilter) {
        filter.value = next
    }

    fun toggleMode() = prefs.toggleMonitor()

    fun retry() {
        armTimeout()
        viewModelScope.launch { source.resync() }
    }

    fun askRename(session: MonitorSession) = rename.ask(session.terminalId, session.alias)

    fun dismissRename() = rename.dismiss()

    fun submitRename(alias: String) = rename.submit(alias)

    fun openAdopt(session: MonitorSession) {
        if (!state.value.adoptable(session.terminalId)) return
        adoptHost.open(session.terminalId, session.title)
    }

    private companion object {
        const val STOP_TIMEOUT_MS = 5_000L
        const val LOAD_TIMEOUT_MS = 10_000L
    }
}

package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.actions.api.StopController
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceSource
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.moveFields
import dev.ccm.orrery.remote.feature.workspace.domain.paneKeyFields
import dev.ccm.orrery.remote.feature.workspace.domain.renameSessionFields
import dev.ccm.orrery.remote.feature.workspace.domain.renameTabFields
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.link.CALM_GRACE_MILLIS
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class WorkspaceViewModel(
    val machineId: String,
    private val source: WorkspaceSource,
    private val clock: AppClock,
    text: (Int) -> String,
    graceMillis: Long = CALM_GRACE_MILLIS,
    private val loadTimeoutMillis: Long = LOAD_TIMEOUT_MILLIS,
    work: CoroutineDispatcher = Dispatchers.Default,
) : ViewModel() {
    private val builder = WorkspaceUiBuilder(machineId, CalmTracker(graceMillis), text)
    private val tabKey = MutableStateFlow<String?>(null)
    private val paneKey = MutableStateFlow<String?>(null)
    private val prefsReady = MutableStateFlow(false)
    private val timedOut = MutableStateFlow(false)
    private val tick = MutableStateFlow(0)
    private var tickJob: Job? = null
    private var timeoutJob: Job? = null

    @Volatile
    private var latest = WorkspaceUi()

    val runner = CommandRunner(viewModelScope, source.commands(machineId), { latest.machineName.ifEmpty { null } }, { latest.role })

    val stopper = StopController(
        commands = source.commands(machineId),
        connected = { latest.online },
        machineName = { latest.machineName.ifEmpty { null } },
        toast = runner::toast,
    )

    private val flags = combine(prefsReady, timedOut, tick) { ready, out, _ -> ready to out }

    val ui: StateFlow<WorkspaceUi> = combine(source.feed(machineId), source.gridMode, tabKey, paneKey, flags) { feed, grid, tab, pane, flag ->
        builder.build(WorkspaceInputs(feed, grid, tab, pane, flag.first, flag.second, clock.nowMillis()))
    }
        .onEach {
            latest = it
            scheduleTick(it.deadlineMillis)
        }
        .flowOn(work)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), WorkspaceUi())

    init {
        viewModelScope.launch {
            val last = try {
                source.lastTab(machineId).first()
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                null
            }
            if (tabKey.value == null) tabKey.value = last
            prefsReady.value = true
        }
        armTimeout()
    }

    private fun armTimeout() {
        timeoutJob?.cancel()
        timedOut.value = false
        timeoutJob = viewModelScope.launch {
            delay(loadTimeoutMillis)
            timedOut.value = true
        }
    }

    private fun scheduleTick(deadline: Long?) {
        tickJob?.cancel()
        tickJob = null
        if (deadline == null) return
        tickJob = viewModelScope.launch {
            delay((deadline - clock.nowMillis()).coerceAtLeast(0L) + 1L)
            tick.value += 1
        }
    }

    fun selectTab(key: String) {
        if (tabKey.value == key) return
        tabKey.value = key
        paneKey.value = null
        viewModelScope.launch { quietly { source.rememberTab(machineId, key) } }
    }

    fun selectPane(key: String) {
        paneKey.value = key
    }

    fun toggleGrid() {
        viewModelScope.launch { quietly { source.setGridMode(!latest.grid) } }
    }

    fun retry() {
        armTimeout()
        source.retry(machineId)
        viewModelScope.launch { quietly { source.resync(machineId) } }
    }

    fun refresh() {
        viewModelScope.launch { quietly { source.commands(machineId).run("ws.get") } }
    }

    fun forget(done: () -> Unit) {
        viewModelScope.launch {
            quietly { source.forget(machineId) }
            done()
        }
    }

    fun answerConfirm(cid: String, ok: Boolean, done: () -> Unit = {}) {
        viewModelScope.launch {
            try {
                source.answerConfirm(machineId, cid, ok)
            } catch (error: CancellationException) {
                throw error
            } catch (error: RemoteCommandException) {
                runner.toast(errorMessage(error.code, error.detail == "role"))
            } catch (error: Exception) {
                runner.toast(errorMessage("internal"))
            } finally {
                done()
            }
        }
    }

    fun renameTab(tab: TabInfo, name: String) {
        if (!runner.requireFull()) return
        runner.launch("ws.rename", renameTabFields(tab.key, name))
    }

    fun renameSession(terminalId: String, alias: String) {
        if (!runner.requireFull()) return
        runner.launch("terminal.alias", renameSessionFields(terminalId, alias))
    }

    fun move(pane: PaneInfo, tabKey: String) {
        if (!runner.requireFull()) return
        runner.launch("ws.move", moveFields(pane.key, tabKey))
    }

    fun reopen() {
        if (!runner.requireFull()) return
        runner.launch("ws.reopen")
    }

    fun compact(pane: PaneInfo) {
        if (!runner.requireFull()) return
        runner.launch("ws.compact", paneKeyFields(pane.key))
    }

    fun close(pane: PaneInfo) {
        if (!runner.requireFull()) return
        runner.launch("ws.close", paneKeyFields(pane.key))
    }

    fun stop(pane: PaneInfo) {
        if (!runner.requireChat()) return
        val content = (latest.body as? UiState.Content)?.value
        val live = content?.model?.panes?.firstOrNull { it.key == pane.key }
        val target = live?.let { p ->
            StopTarget(p.key, p.title, p.isAgent && p.isRunning, p.terminalId?.let { content.facts[it] }?.statusSinceMillis)
        }
        viewModelScope.launch { stopper.stop(target) }
    }

    private suspend fun quietly(block: suspend () -> Unit) {
        try {
            block()
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return
        }
    }

    private companion object {
        const val STOP_TIMEOUT_MILLIS = 5_000L
        const val LOAD_TIMEOUT_MILLIS = 10_000L
    }
}

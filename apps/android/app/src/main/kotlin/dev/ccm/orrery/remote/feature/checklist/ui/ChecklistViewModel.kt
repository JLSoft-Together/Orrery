package dev.ccm.orrery.remote.feature.checklist.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.checklist.data.ChecklistApi
import dev.ccm.orrery.remote.feature.checklist.data.ChecklistCall
import dev.ccm.orrery.remote.feature.checklist.data.ChecklistFeed
import dev.ccm.orrery.remote.feature.checklist.data.ChecklistSource
import dev.ccm.orrery.remote.feature.checklist.data.toData
import dev.ccm.orrery.remote.feature.checklist.domain.CONFIRM_RELOAD_MS
import dev.ccm.orrery.remote.feature.checklist.domain.CheckView
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistData
import dev.ccm.orrery.remote.feature.checklist.domain.ChecklistItem
import dev.ccm.orrery.remote.feature.checklist.domain.checklistFailureText
import dev.ccm.orrery.remote.feature.checklist.domain.pollDelay
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.commandMessage
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class ChecklistUi(
    val body: UiState<ChecklistData> = UiState.Loading,
    val canFull: Boolean = false,
    val starting: Boolean = false,
)

class ChecklistViewModel(
    val machineId: String,
    val root: String,
    private val source: ChecklistSource,
    private val resolve: (UiText) -> String,
) : ViewModel() {
    private val commands = source.commands(machineId)
    private val api = ChecklistApi(commands)
    private val state = MutableStateFlow(ChecklistUi())
    private var feed = ChecklistFeed("", LinkState(), MachineView())
    private var poll: Job? = null
    private var generation = 0

    val ui: StateFlow<ChecklistUi> = state

    val runner = CommandRunner(viewModelScope, commands, { feed.machineName.ifEmpty { null } }, { feed.view.role })

    init {
        viewModelScope.launch {
            source.feed(machineId).collect { next ->
                feed = next
                state.update { it.copy(canFull = next.view.role.canFull) }
            }
        }
        load()
    }

    fun load() {
        state.update { if (it.body is UiState.Content) it else it.copy(body = UiState.Loading) }
        reload()
    }

    fun reload() {
        val gen = ++generation
        viewModelScope.launch {
            when (val call = api.get(root)) {
                is ChecklistCall.Failed -> {
                    if (gen == generation && state.value.body !is UiState.Content) {
                        state.update { it.copy(body = UiState.Error(resolve(failureText(call)))) }
                    } else if (gen == generation) {
                        runner.toast(failureText(call))
                    }
                }
                else -> {
                    if (gen != generation) return@launch
                    val data = call.toData()
                    state.update { it.copy(body = UiState.Content(data)) }
                    sync(data)
                }
            }
        }
    }

    fun toggle(item: ChecklistItem, done: Boolean) {
        if (!runner.requireFull()) return
        viewModelScope.launch {
            handle(api.toggle(root, item.id, done), null)
        }
    }

    fun run() {
        if (!runner.requireFull()) return
        viewModelScope.launch {
            state.update { it.copy(starting = true) }
            poll?.cancel()
            poll = null
            try {
                handle(api.run(root), UiText.Res(R.string.v_cl_run_started))
            } finally {
                state.update { it.copy(starting = false) }
            }
        }
    }

    private fun sync(data: ChecklistData) {
        if (data.view != CheckView.Running) {
            poll?.cancel()
            poll = null
            return
        }
        if (poll?.isActive == true) return
        poll = viewModelScope.launch {
            var ticks = 0
            while (true) {
                delay(pollDelay(ticks))
                ticks++
                reload()
            }
        }
    }

    private fun handle(call: ChecklistCall, success: UiText?) {
        when (call) {
            is ChecklistCall.Done -> {
                if (success != null) runner.toast(success)
                reload()
            }
            ChecklistCall.Cancelled -> runner.toast(UiText.Res(R.string.v_cancelled))
            ChecklistCall.Pending -> {
                runner.toast(UiText.Res(R.string.v_wait_confirm))
                reloadAfterConfirm()
            }
            is ChecklistCall.Failed -> runner.toast(failureText(call))
        }
    }

    private fun reloadAfterConfirm() {
        viewModelScope.launch {
            source.feed(machineId).map { it.view.confirms.size }.distinctUntilChanged().drop(1).first { it == 0 }
            delay(CONFIRM_RELOAD_MS)
            reload()
        }
    }

    private fun failureText(call: ChecklistCall.Failed): UiText {
        val command = call.command
        if (command != null) return commandMessage(command, feed.machineName.ifEmpty { null })
        return checklistFailureText(call.code, call.detail, call.roleDenied)
    }
}

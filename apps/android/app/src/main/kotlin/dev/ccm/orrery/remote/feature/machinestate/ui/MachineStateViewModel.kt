package dev.ccm.orrery.remote.feature.machinestate.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.machinestate.data.MachineStateSource
import dev.ccm.orrery.remote.feature.machinestate.data.StateFeed
import dev.ccm.orrery.remote.feature.machinestate.data.StateMachine
import dev.ccm.orrery.remote.feature.machinestate.domain.MachineState
import dev.ccm.orrery.remote.feature.machinestate.domain.handoffFields
import dev.ccm.orrery.remote.feature.machinestate.domain.handoffTargets
import dev.ccm.orrery.remote.feature.machinestate.domain.machineStateFromReply
import dev.ccm.orrery.remote.feature.machinestate.domain.paneTitles
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.commandMessage
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import dev.ccm.orrery.remote.remote.store.isTrue
import dev.ccm.orrery.remote.remote.store.orNull
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

private data class CardLoad(val state: MachineState? = null, val error: UiText? = null, val loading: Boolean = true)

class MachineStateViewModel(
    private val source: MachineStateSource,
    private val refreshMillis: Long = REFRESH_MILLIS,
) : ViewModel() {
    private val machines = MutableStateFlow<List<StateMachine>>(emptyList())
    private val feeds = MutableStateFlow<Map<String, StateFeed>>(emptyMap())
    private val loads = MutableStateFlow<Map<String, CardLoad>>(emptyMap())
    private val sending = MutableStateFlow<Set<String>>(emptySet())
    private val pick = MutableStateFlow<HandoffPick?>(null)
    private val refreshing = MutableStateFlow(false)
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = BUFFER)
    private val generations = HashMap<String, Int>()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val ui: StateFlow<MachineStatesUi> = combine(machines, feeds, loads, sending, combine(pick, refreshing, ::Pair)) { list, feedMap, loadMap, busy, extra ->
        MachineStatesUi(
            cards = list.map { cardOf(it, feedMap[it.id] ?: StateFeed(), loadMap[it.id] ?: CardLoad(), busy) },
            pick = extra.first,
            refreshing = extra.second,
        )
    }.stateIn(viewModelScope, SharingStarted.Eagerly, MachineStatesUi())

    init {
        source.feeds.onEach { feeds.value = it }.launchIn(viewModelScope)
        source.machines.onEach { list ->
            machines.value = list
            for (machine in list) if (machine.id !in loads.value) load(machine.id)
        }.launchIn(viewModelScope)
    }

    private fun cardOf(machine: StateMachine, feed: StateFeed, load: CardLoad, busy: Set<String>): MachineCardUi {
        val body = when {
            load.state != null -> CardBody.Loaded(load.state)
            load.loading -> CardBody.Loading
            load.error != null -> CardBody.Error(load.error)
            else -> CardBody.Loading
        }
        val mine = busy.filter { it.startsWith("${machine.id}$SEP") }.map { it.substringAfter(SEP) }.toSet()
        return MachineCardUi(machine.id, machine.label, feed.link, feed.view.role.canFull, body, mine)
    }

    private fun load(id: String) {
        val generation = (generations[id] ?: 0) + 1
        generations[id] = generation
        loads.update { it + (id to (it[id] ?: CardLoad()).copy(loading = true)) }
        viewModelScope.launch {
            val result = source.fetchState(id)
            if (generations[id] != generation) return@launch
            when (result) {
                is CommandResult.Ok -> {
                    val parsed = machineStateFromReply(result.reply)
                    loads.update {
                        it + (id to if (parsed != null) CardLoad(parsed, null, false) else CardLoad(it[id]?.state, errorMessage("invalid"), false))
                    }
                }
                is CommandResult.Failed -> {
                    val text = commandMessage(result.error, labelOf(id))
                    loads.update { it + (id to CardLoad(it[id]?.state, text, false)) }
                }
            }
        }
    }

    private fun labelOf(id: String): String? = machines.value.firstOrNull { it.id == id }?.label

    fun retry(id: String) = load(id)

    fun refresh() {
        if (refreshing.value) return
        refreshing.value = true
        for (machine in machines.value) load(machine.id)
        viewModelScope.launch {
            delay(refreshMillis)
            refreshing.value = false
        }
    }

    fun handoff(machineId: String, project: String) {
        val feed = feeds.value[machineId] ?: StateFeed()
        if (!roleAllows(feed.view.role, RoleNeed.Full)) {
            toastFlow.tryEmit(ToastMessage(roleNeedMessage(RoleNeed.Full)))
            return
        }
        val state = loads.value[machineId]?.state ?: return
        val target = state.projects.firstOrNull { it.name == project } ?: return
        if (!target.canHandoff) return
        if (target.agents.size > 1) {
            pick.value = HandoffPick(machineId, project, handoffTargets(target.agents, paneTitles(feed.view.workspace)))
        } else {
            send(machineId, project, target.agents.first())
        }
    }

    fun pickPane(paneKey: String) {
        val chosen = pick.value ?: return
        pick.value = null
        send(chosen.machineId, chosen.project, paneKey)
    }

    fun dismissPick() {
        pick.value = null
    }

    private fun send(machineId: String, project: String, paneKey: String) {
        val handoff = loads.value[machineId]?.state?.projects?.firstOrNull { it.name == project }?.handoff ?: return
        val busyKey = "$machineId$SEP$project"
        if (busyKey in sending.value) return
        sending.update { it + busyKey }
        viewModelScope.launch {
            try {
                val result = source.commands(machineId).run("ws.handoff", handoffFields(paneKey, handoff.name))
                when (result) {
                    is CommandResult.Ok -> when {
                        result.reply["cancelled"].isTrue() -> Unit
                        result.reply["confirm"].orNull() != null -> toastFlow.tryEmit(ToastMessage(UiText.Res(R.string.v_wait_confirm)))
                        else -> toastFlow.tryEmit(ToastMessage(UiText.Res(R.string.ms_prefilled)))
                    }
                    is CommandResult.Failed -> {
                        val retry = if (result.error.retryable) ({ send(machineId, project, paneKey) }) else null
                        toastFlow.tryEmit(ToastMessage(commandMessage(result.error, labelOf(machineId)), retry))
                    }
                }
            } finally {
                sending.update { it - busyKey }
            }
        }
    }

    private companion object {
        const val REFRESH_MILLIS = 600L
        const val BUFFER = 8
        const val SEP = "\u0000"
    }
}

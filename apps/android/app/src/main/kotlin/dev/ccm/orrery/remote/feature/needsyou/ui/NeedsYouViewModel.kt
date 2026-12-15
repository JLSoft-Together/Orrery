package dev.ccm.orrery.remote.feature.needsyou.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.api.MENU_UNDO_MILLIS
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.feature.inbox.api.InboxEntry
import dev.ccm.orrery.remote.feature.inbox.api.NeedsItem
import dev.ccm.orrery.remote.feature.needsyou.data.NeedsSource
import dev.ccm.orrery.remote.feature.needsyou.data.SwitchCommands
import dev.ccm.orrery.remote.feature.needsyou.domain.NeedsRow
import dev.ccm.orrery.remote.feature.needsyou.domain.PushedCount
import dev.ccm.orrery.remote.feature.needsyou.domain.SNOOZE_MINUTES
import dev.ccm.orrery.remote.feature.needsyou.domain.buildNeeds
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.commandMessage
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

const val PUSHED_REFRESH_MILLIS = 15_000L

data class NeedsUi(val loading: Boolean = true, val rows: List<NeedsRow> = emptyList()) {
    val count: Int get() = rows.sumOf { if (it is NeedsRow.Pushed) it.count else 1 }
}

class NeedsYouViewModel(
    inbox: InboxEntry,
    private val source: NeedsSource,
    private val pushed: suspend (Long) -> Map<String, Pair<Int, Long>>,
    private val now: () -> Long,
    undoMillis: Long = MENU_UNDO_MILLIS,
) : ViewModel() {
    private val hidden = MutableStateFlow<Set<String>>(emptySet())
    private val pushedFlow = MutableStateFlow<Map<String, PushedCount>>(emptyMap())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 4)
    private val busy = AtomicBoolean(false)
    private val switch = SwitchCommands(source)
    private var names: Map<String, String> = emptyMap()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val answerer = MenuAnswerer(switch, { names[switch.machineId] }, { text: UiText -> toastFlow.tryEmit(ToastMessage(text)) }, undoMillis)

    val ui: StateFlow<NeedsUi> = combine(inbox.needs(), inbox.machines(), pushedFlow, hidden) { items, machines, push, hide ->
        names = machines.associate { it.id to it.name }
        NeedsUi(loading = false, rows = buildNeeds(items, machines, push, hide))
    }
        .flowOn(Dispatchers.Default)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), NeedsUi())

    init {
        viewModelScope.launch {
            while (true) {
                pushedFlow.value = runCatching { pushed(now()) }.getOrDefault(emptyMap()).mapValues { PushedCount(it.value.first, it.value.second) }
                delay(PUSHED_REFRESH_MILLIS)
            }
        }
    }

    fun pick(item: NeedsItem, choice: Int) {
        val sig = item.sig ?: return
        val menu = RemoteMenu(sig, RemoteMenuKind.Ask, item.text.orEmpty(), item.choices.map { RemoteMenuItem(it.index, it.label) })
        if (!busy.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                switch.machineId = item.machineId
                val outcome = answerer.answer(item.paneKey, menu, sig, choice, proceed = { switch.link.isReady })
                if (outcome == MenuOutcome.Sent) hidden.update { it + item.key }
            } finally {
                busy.set(false)
            }
        }
    }

    fun snooze(item: NeedsItem) {
        if (!item.canSnooze || !busy.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                switch.machineId = item.machineId
                val fields = buildJsonObject {
                    put("paneKey", JsonPrimitive(item.paneKey))
                    put("minutes", JsonPrimitive(SNOOZE_MINUTES))
                }
                when (val result = switch.run("ws.snooze", fields, null)) {
                    is CommandResult.Ok -> {
                        hidden.update { it + item.key }
                        toastFlow.tryEmit(ToastMessage(UiText.Res(R.string.queue_snoozed, listOf(SNOOZE_MINUTES))))
                    }
                    is CommandResult.Failed -> toastFlow.tryEmit(ToastMessage(commandMessage(result.error, names[item.machineId])))
                }
            } finally {
                busy.set(false)
            }
        }
    }
}

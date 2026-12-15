package dev.ccm.orrery.remote.feature.inbox.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.api.MENU_UNDO_MILLIS
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.feature.inbox.data.InboxSource
import dev.ccm.orrery.remote.feature.inbox.data.SwitchCommands
import dev.ccm.orrery.remote.feature.inbox.domain.AllInbox
import dev.ccm.orrery.remote.feature.inbox.domain.AllInboxRow
import dev.ccm.orrery.remote.feature.inbox.domain.MachineInbox
import dev.ccm.orrery.remote.feature.inbox.domain.mergeInbox
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.ToastMessage
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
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

data class AllInboxUi(val loading: Boolean = true, val inbox: AllInbox = AllInbox(emptyList()))

class AllInboxViewModel(
    private val source: InboxSource,
    private val appScope: CoroutineScope,
    undoMillis: Long = MENU_UNDO_MILLIS,
) : ViewModel() {
    private val hidden = MutableStateFlow<Set<String>>(emptySet())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 4)
    private val busy = AtomicBoolean(false)
    private val switch = SwitchCommands(source)
    private var latest: List<MachineInbox> = emptyList()
    private var added: Set<String> = emptySet()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val answerer = MenuAnswerer(switch, { latest.firstOrNull { it.id == switch.machineId }?.name }, { text: UiText -> toastFlow.tryEmit(ToastMessage(text)) }, undoMillis)

    val ui: StateFlow<AllInboxUi> = combine(source.all(), hidden) { machines, hide ->
        latest = machines
        AllInboxUi(loading = machines.any { !it.workspace.loaded } && machines.none { it.workspace.loaded }, inbox = mergeInbox(machines, hide))
    }
        .flowOn(Dispatchers.Default)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), AllInboxUi())

    init {
        viewModelScope.launch { added = source.enterAll() }
    }

    fun pick(item: AllInboxRow, choice: RemoteMenuItem) {
        val menu = item.row.pane.menu ?: return
        if (!busy.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                switch.machineId = item.machineId
                val outcome = answerer.answer(item.row.pane.key, menu, menu.sig, choice.index, proceed = { switch.link.isReady })
                if (outcome == MenuOutcome.Sent) hidden.update { it + item.key }
            } finally {
                busy.set(false)
            }
        }
    }

    override fun onCleared() {
        val release = added
        appScope.launch { source.leave(release) }
    }
}

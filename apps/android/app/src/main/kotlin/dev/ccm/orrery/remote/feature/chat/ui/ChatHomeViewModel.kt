package dev.ccm.orrery.remote.feature.chat.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.feature.chat.data.ChatSource
import dev.ccm.orrery.remote.remote.command.RemoteMenu
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import kotlinx.coroutines.flow.update
import dev.ccm.orrery.remote.feature.chat.domain.OpenTarget
import dev.ccm.orrery.remote.feature.chat.domain.openTarget
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

class ChatHomeViewModel(
    val machineId: String,
    private val source: ChatSource,
    text: (UiText) -> String,
    private val loadTimeoutMillis: Long = LOAD_TIMEOUT_MILLIS,
    private val openWaitMillis: Long = OPEN_WAIT_MILLIS,
    work: CoroutineDispatcher = Dispatchers.Default,
) : ViewModel() {
    private val builder = ChatHomeBuilder(text)
    private val query = MutableStateFlow("")
    private val timedOut = MutableStateFlow(false)
    private val awayIds = MutableStateFlow<Set<String>?>(null)
    private var timeoutJob: Job? = null
    private val openFlow = MutableSharedFlow<OpenTarget>(extraBufferCapacity = 4)

    @Volatile
    private var latest = ChatHomeUi()

    val runner = CommandRunner(viewModelScope, source.commands(machineId), { latest.machineName.ifEmpty { null } }, { latest.role })

    val opens: SharedFlow<OpenTarget> = openFlow.asSharedFlow()

    val ui: StateFlow<ChatHomeUi> = combine(source.feed(machineId), query, timedOut) { feed, q, out ->
        builder.build(ChatHomeInputs(feed, q, out))
    }
        .onEach { latest = it }
        .combine(awayIds) { built, ids -> built.onlyTerminals(ids) }
        .flowOn(work)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), ChatHomeUi())

    init {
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

    fun setAwayIds(ids: Set<String>?) {
        awayIds.value = ids
    }

    fun setQuery(value: String) {
        query.value = value
    }

    fun retry() {
        armTimeout()
        source.retry(machineId)
    }

    val answerer = MenuAnswerer(source.commands(machineId), { latest.machineName.ifEmpty { null } }, runner::toast)

    private val sentFlow = MutableStateFlow<Map<String, SentMenu>>(emptyMap())
    private val answering = MutableStateFlow(false)

    val sentRows: StateFlow<Map<String, SentMenu>> = sentFlow
    val busy: StateFlow<Boolean> = answering

    private fun paneMenu(paneKey: String): RemoteMenu? {
        val content = (latest.body as? UiState.Content)?.value ?: return null
        return (content.waiting + content.rest).firstOrNull { it.key == paneKey }?.row?.pane?.menu
    }

    fun answer(paneKey: String, item: RemoteMenuItem) {
        val menu = paneMenu(paneKey) ?: return
        if (!runner.requireChat()) return
        if (!answering.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                val outcome = answerer.answer(paneKey, menu, menu.sig, item.index, proceed = { latest.online && paneMenu(paneKey)?.sig == menu.sig })
                if (outcome == MenuOutcome.Sent) sentFlow.update { it + (paneKey to SentMenu(menu.sig, item.label)) }
            } finally {
                answering.value = false
            }
        }
    }

    fun targetOf(row: ChatRowUi): OpenTarget = openTarget(row.row.pane, latest.chatEnabled)

    fun openNew(preset: String, dir: String) {
        viewModelScope.launch {
            if (!runner.requireFull()) return@launch
            val fields = buildJsonObject {
                put("cwd", JsonPrimitive(dir))
                put("preset", JsonPrimitive(preset))
            }
            val reply = runner.run("ws.open", fields) ?: return@launch
            val key = reply["paneKey"].asString() ?: return@launch
            val appeared = withTimeoutOrNull(openWaitMillis) {
                source.feed(machineId).first { builder.workspaceOf(it).tabOfPane(key) != null }
            }
            val pane = appeared?.let { builder.workspaceOf(it).tabOfPane(key)?.pane(key) }
            if (pane != null) openFlow.emit(openTarget(pane, appeared.view.chatEnabled)) else runner.toast(UiText.Res(R.string.pane_opened))
        }
    }

    private companion object {
        const val LOAD_TIMEOUT_MILLIS = 10_000L
        const val OPEN_WAIT_MILLIS = 8_000L
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}

package dev.ccm.orrery.remote.feature.chat.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.actions.api.DangerAsk
import dev.ccm.orrery.remote.feature.actions.api.DangerController
import dev.ccm.orrery.remote.feature.actions.api.MENU_UNDO_MILLIS
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.MenuOutcome
import dev.ccm.orrery.remote.feature.actions.api.StopController
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.feature.drafts.api.DraftsEntry
import dev.ccm.orrery.remote.feature.outbox.api.Enqueued
import dev.ccm.orrery.remote.feature.outbox.api.OutboxEntryPoint
import dev.ccm.orrery.remote.feature.chat.data.ChatFeed
import dev.ccm.orrery.remote.feature.chat.data.ChatLogCache
import dev.ccm.orrery.remote.feature.chat.data.ChatSender
import dev.ccm.orrery.remote.feature.chat.data.ChatSource
import dev.ccm.orrery.remote.feature.chat.data.ChatWatcher
import dev.ccm.orrery.remote.feature.chat.data.SENT_TTL_MILLIS
import dev.ccm.orrery.remote.feature.chat.domain.ChatWorkspace
import dev.ccm.orrery.remote.feature.chat.domain.NEEDS_AUTH
import dev.ccm.orrery.remote.feature.chat.domain.OpenTarget
import dev.ccm.orrery.remote.feature.chat.domain.OutboxItem
import dev.ccm.orrery.remote.feature.chat.domain.OutboxState
import dev.ccm.orrery.remote.feature.chat.domain.openTarget
import dev.ccm.orrery.remote.feature.chat.domain.PaneRail
import dev.ccm.orrery.remote.feature.chat.domain.sendable
import dev.ccm.orrery.remote.feature.chat.domain.sessionAliases
import dev.ccm.orrery.remote.feature.chat.domain.shellBlocked
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.DangerVerdict
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.wakePane
import dev.ccm.orrery.remote.remote.store.asString
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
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

data class SentMenu(val sig: String, val label: String)

class ChatViewModel(
    val machineId: String,
    val paneKey: String,
    private val source: ChatSource,
    cache: ChatLogCache,
    detached: CoroutineScope,
    text: (UiText) -> String,
    work: CoroutineDispatcher = Dispatchers.Default,
    sentTtlMillis: Long = SENT_TTL_MILLIS,
    undoMillis: Long = MENU_UNDO_MILLIS,
    val danger: DangerController = DangerController(),
    private val drafts: DraftsEntry? = null,
    private val queue: OutboxEntryPoint? = null,
) : ViewModel() {
    val watcher = ChatWatcher(
        paneKey = paneKey,
        commands = source.commands(machineId),
        events = source.events(machineId),
        scope = viewModelScope,
        detached = detached,
        cache = cache,
        cacheKey = "$machineId|$paneKey",
    )
    private val builder = ChatUiBuilder(paneKey, text)

    @Volatile
    private var latest = ChatUi()

    @Volatile
    private var woken = false

    val runner = CommandRunner(viewModelScope, source.commands(machineId), { latest.machineName.ifEmpty { null } }, { latest.role })

    val sender = ChatSender(
        paneKey = paneKey,
        commands = source.commands(machineId),
        scope = viewModelScope,
        logItems = { watcher.state.value.log.items },
        reauthorize = { value -> danger.prompt.ask(DangerAsk(value, NEEDS_AUTH)) },
        sentTtlMillis = sentTtlMillis,
    )

    val stopper = StopController(
        commands = source.commands(machineId),
        connected = { latest.online },
        machineName = { latest.machineName.ifEmpty { null } },
        toast = runner::toast,
    )

    val answerer = MenuAnswerer(source.commands(machineId), { latest.machineName.ifEmpty { null } }, runner::toast, undoMillis)

    val outbox: StateFlow<List<OutboxItem>> = sender.outbox

    private val sentMenu = MutableStateFlow<SentMenu?>(null)
    private val answering = MutableStateFlow(false)
    private val submitting = MutableStateFlow(false)

    private val openFlow = MutableSharedFlow<OpenTarget>(extraBufferCapacity = 4)

    val opens: SharedFlow<OpenTarget> = openFlow.asSharedFlow()
    val sent: StateFlow<SentMenu?> = sentMenu
    val busy: StateFlow<Boolean> = answering

    val ui: StateFlow<ChatUi> = combine(source.feed(machineId), watcher.state) { feed, read -> builder.build(feed, read) }
        .onEach {
            latest = it
            wakeIfParked(it)
        }
        .flowOn(work)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), ChatUi())

    init {
        watcher.start()
        viewModelScope.launch { watcher.state.collect { sender.reconcile(it.log.items) } }
    }

    private fun wakeIfParked(ui: ChatUi) {
        val parked = ui.pane?.rail == PaneRail.Parked
        if (!parked) woken = false
        if (!parked || woken || !ui.online || !ui.role.canChat) return
        woken = true
        viewModelScope.launch { source.commands(machineId).wakePane(paneKey) }
    }

    fun loadOlder() {
        viewModelScope.launch { watcher.loadOlder() }
    }

    fun retry() {
        source.retry(machineId)
        viewModelScope.launch { watcher.watch() }
    }

    fun submit(raw: String, accepted: () -> Unit = {}) {
        val value = sendable(raw) ?: return
        val role = latest.role
        if (!role.canChat) {
            runner.requireChat()
            return
        }
        if (shellBlocked(role, value)) {
            runner.toast(UiText.Res(R.string.role_need_full_shell))
            return
        }
        if (!submitting.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                val verdict = danger.check(latest.rules, value)
                if (verdict == DangerVerdict.Cancelled) return@launch
                drafts?.hold(machineId, paneKey)
                accepted()
                val safe = verdict == DangerVerdict.Safe
                if (safe && !latest.online && queueOffline(value)) {
                    drafts?.delivered(machineId, paneKey)
                    return@launch
                }
                val delivered = sender.send(value, authed = verdict == DangerVerdict.Authed)
                if (!delivered && safe && movedToOutbox()) {
                    drafts?.delivered(machineId, paneKey)
                } else if (delivered) {
                    drafts?.delivered(machineId, paneKey)
                } else {
                    drafts?.failed(machineId, paneKey)
                }
            } finally {
                submitting.value = false
            }
        }
    }

    private suspend fun queueOffline(text: String): Boolean {
        val box = queue ?: return false
        return when (box.enqueue(machineId, paneKey, text)) {
            Enqueued.Queued -> {
                runner.toast(UiText.Res(R.string.outbox_queued))
                true
            }
            Enqueued.Full -> {
                runner.toast(UiText.Res(R.string.outbox_full))
                false
            }
            Enqueued.Rejected -> false
        }
    }

    private suspend fun movedToOutbox(): Boolean {
        val failed = sender.outbox.value.lastOrNull { it.state == OutboxState.Unsent && it.error == OFFLINE_CODE } ?: return false
        if (!queueOffline(failed.text)) return false
        sender.discard(failed.id)
        return true
    }

    suspend fun restoredDraft(): String? = drafts?.restore(machineId, paneKey)

    fun draftChanged(text: String) {
        drafts?.update(machineId, paneKey, text)
    }

    fun flushDraft() {
        drafts?.flush(machineId, paneKey)
    }

    fun resend(id: Int) {
        viewModelScope.launch { sender.resend(id) }
    }

    fun discard(id: Int) = sender.discard(id)

    fun stop() {
        val content = (latest.body as? UiState.Content)?.value ?: return
        if (!runner.requireChat()) return
        val pane = content.pane
        viewModelScope.launch { stopper.stop(StopTarget(pane.key, pane.title, pane.isRunning, content.facts.statusSinceMillis)) }
    }

    fun answer(item: RemoteMenuItem) {
        val menu = latest.pane?.menu ?: return
        if (!runner.requireChat()) return
        if (!answering.compareAndSet(false, true)) return
        viewModelScope.launch {
            try {
                val outcome = answerer.answer(
                    paneKey = paneKey,
                    menu = menu,
                    sig = menu.sig,
                    index = item.index,
                    proceed = { latest.online && latest.pane?.menu?.sig == menu.sig },
                )
                if (outcome == MenuOutcome.Sent) sentMenu.value = SentMenu(menu.sig, item.label)
            } finally {
                answering.value = false
            }
        }
    }

    fun openShell(dir: String) {
        if (!runner.requireFull()) return
        viewModelScope.launch {
            val fields = buildJsonObject {
                put("cwd", JsonPrimitive(dir))
                put("preset", JsonPrimitive("shell"))
            }
            val reply = runner.run("ws.open", fields) ?: return@launch
            val key = reply["paneKey"].asString() ?: return@launch
            val found = withTimeoutOrNull(OPEN_WAIT_MILLIS) {
                source.feed(machineId).first { workspaceOf(it).tabOfPane(key) != null }
            }
            val pane = found?.let { workspaceOf(it).tabOfPane(key)?.pane(key) }
            if (pane != null) openFlow.emit(openTarget(pane, found.view.chatEnabled)) else runner.toast(UiText.Res(R.string.pane_opened))
        }
    }

    private fun workspaceOf(feed: ChatFeed): ChatWorkspace =
        ChatWorkspace.parse(feed.view.workspace, sessionAliases(feed.view.snapshot))

    fun pause() = watcher.pause()

    fun resume() = watcher.resume()

    override fun onCleared() {
        sender.close()
        watcher.close()
    }

    private companion object {
        const val OPEN_WAIT_MILLIS = 8_000L
        const val OFFLINE_CODE = "offline"
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}

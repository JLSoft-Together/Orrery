package dev.ccm.orrery.remote.feature.queue.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.actions.api.DangerController
import dev.ccm.orrery.remote.feature.actions.api.MENU_UNDO_MILLIS
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.queue.data.QueueFeed
import dev.ccm.orrery.remote.feature.queue.data.QueueSource
import dev.ccm.orrery.remote.feature.queue.domain.QUEUE_DEFAULT_SNOOZE_MINUTES
import dev.ccm.orrery.remote.feature.queue.domain.QueueDriver
import dev.ccm.orrery.remote.feature.queue.domain.QueueFlow
import dev.ccm.orrery.remote.feature.queue.domain.QueueSlot
import dev.ccm.orrery.remote.feature.queue.domain.QueueTimings
import dev.ccm.orrery.remote.feature.queue.domain.parseQueueWorkspace
import dev.ccm.orrery.remote.remote.caps.QUEUE_CAP
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.launch

class QueueViewModel(
    val machineId: String,
    private val source: QueueSource,
    clock: AppClock,
    timings: QueueTimings = QueueTimings(),
    undoMillis: Long = MENU_UNDO_MILLIS,
    val danger: DangerController = DangerController(),
) : ViewModel() {
    private val flow = QueueFlow(clock::nowMillis)
    private val uiFlow = MutableStateFlow(QueueUi())
    private var feed = QueueFeed("", LinkState(), MachineView())
    private var synced = false
    private var hintSeen = false
    private val commands = source.commands(machineId)
    private val name: () -> String? = { feed.machineName.ifEmpty { null } }

    val runner = CommandRunner(viewModelScope, commands, name) { feed.view.role }
    val answerer = MenuAnswerer(commands, name, runner::toast, undoMillis)

    private val driver = QueueDriver(
        scope = viewModelScope,
        flow = flow,
        commands = commands,
        answerer = answerer,
        danger = danger,
        rules = { DangerRules.fromHello(feed.view.hello) },
        toast = runner::toast,
        machineName = name,
        allowed = runner::requireChat,
        notify = ::publish,
        timings = timings,
    )

    val ui: StateFlow<QueueUi> = uiFlow

    init {
        source.feed(machineId).onEach(::apply).launchIn(viewModelScope)
    }

    private fun live(): Boolean = feed.link.isReady && feed.view.workspace != null && !feed.view.stale

    private fun apply(next: QueueFeed) {
        feed = next
        val live = live()
        if (live) synced = true
        flow.sync(parseQueueWorkspace(next.view.workspace), live)
        driver.watchGone()
        publish()
    }

    private fun publish() {
        uiFlow.value = QueueUi(
            machineName = feed.machineName,
            link = feed.link,
            enabled = live(),
            cap = feed.view.hasCap(QUEUE_CAP),
            synced = synced,
            current = flow.cardOf(driver::draftOf),
            position = flow.position,
            total = flow.total,
            skipped = flow.skippedCount,
            chatEnabled = feed.view.chatEnabled,
            hintShown = !hintSeen,
        )
    }

    private fun slotOf(card: QueueCardUi): QueueSlot? = flow.slot(card.key)?.takeIf { it.id == card.id }

    private fun act(card: QueueCardUi, block: suspend (QueueSlot) -> Unit) {
        hintSeen = true
        val slot = slotOf(card) ?: return
        viewModelScope.launch { block(slot) }
    }

    fun pick(card: QueueCardUi, item: RemoteMenuItem) {
        if (!uiFlow.value.enabled) return
        act(card) { driver.pick(it, item) }
    }

    fun setDraft(card: QueueCardUi, text: String) {
        slotOf(card)?.let { driver.setDraft(it.key, text) }
    }

    fun send(card: QueueCardUi) {
        if (!uiFlow.value.enabled) return
        act(card) { driver.reply(it) }
    }

    fun snooze(card: QueueCardUi, minutes: Int = QUEUE_DEFAULT_SNOOZE_MINUTES) {
        if (!uiFlow.value.enabled || !uiFlow.value.cap) return
        act(card) { driver.snooze(it, minutes) }
    }

    fun undoSnooze(card: QueueCardUi) {
        if (!uiFlow.value.enabled) return
        act(card) { driver.undoSnooze(it) }
    }

    fun skip(card: QueueCardUi) {
        if (!uiFlow.value.enabled) return
        act(card) { driver.skip(it) }
    }

    fun reload(card: QueueCardUi) {
        slotOf(card)?.let(driver::reload)
    }

    fun reviewSkipped() {
        flow.reviewSkipped()
        publish()
    }

    fun retry() = source.retry(machineId)

    override fun onCleared() {
        driver.cancelTimers()
    }
}

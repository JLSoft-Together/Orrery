package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.runtime.Immutable
import dev.ccm.orrery.remote.feature.queue.domain.QueueFlow
import dev.ccm.orrery.remote.feature.queue.domain.QueuePhase
import dev.ccm.orrery.remote.feature.queue.domain.QueueQuestion
import dev.ccm.orrery.remote.feature.queue.domain.QueueSlot
import dev.ccm.orrery.remote.feature.queue.domain.queueChoices
import dev.ccm.orrery.remote.feature.queue.domain.queueQuestion
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem
import dev.ccm.orrery.remote.remote.command.RemoteMenuKind
import dev.ccm.orrery.remote.remote.link.LinkState

@Immutable
data class QueueChoice(val item: RemoteMenuItem, val primary: Boolean)

@Immutable
data class QueueCardUi(
    val id: Int,
    val key: String,
    val title: String,
    val agent: String?,
    val tabName: String,
    val waitingSinceMillis: Long,
    val phase: QueuePhase,
    val question: QueueQuestion,
    val choices: List<QueueChoice>,
    val hasMenu: Boolean,
    val draft: String,
    val pickedLabel: String,
    val snoozeMinutes: Int,
    val actionable: Boolean,
    val canResend: Boolean,
    val sessionId: String?,
    val isAgent: Boolean,
)

@Immutable
data class QueueUi(
    val machineName: String = "",
    val link: LinkState = LinkState(),
    val enabled: Boolean = false,
    val cap: Boolean = false,
    val synced: Boolean = false,
    val current: QueueCardUi? = null,
    val position: Int = 1,
    val total: Int = 0,
    val skipped: Int = 0,
    val chatEnabled: Boolean = false,
    val hintShown: Boolean = true,
)

fun QueueSlot.toCard(draft: String): QueueCardUi {
    val menu = pane.menu
    val permission = menu != null && (menu.kind == RemoteMenuKind.Permission || menu.kind == RemoteMenuKind.CodexApproval)
    val choices = queueChoices(pane).mapIndexed { index, item -> QueueChoice(item, permission && index == 0) }
    return QueueCardUi(
        id = id,
        key = key,
        title = pane.title,
        agent = pane.agent,
        tabName = tabName,
        waitingSinceMillis = waitingSince,
        phase = phase,
        question = queueQuestion(pane),
        choices = choices,
        hasMenu = menu != null,
        draft = draft,
        pickedLabel = pickedLabel.orEmpty(),
        snoozeMinutes = snoozeMinutes,
        actionable = actionable,
        canResend = canResend,
        sessionId = pane.sessionId,
        isAgent = pane.isAgent,
    )
}

fun QueueFlow.cardOf(draftOf: (String) -> String): QueueCardUi? = current?.let { it.toCard(draftOf(it.key)) }

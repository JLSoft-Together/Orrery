package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DesktopWindows
import androidx.compose.material.icons.outlined.TaskAlt
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material.icons.rounded.Send
import androidx.compose.material.icons.rounded.Snooze
import androidx.compose.material.icons.rounded.SyncProblem
import androidx.compose.material.icons.rounded.Undo
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.AgentTile
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryNote
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.queue.domain.QueueElapsedUnit
import dev.ccm.orrery.remote.feature.queue.domain.QueuePhase
import dev.ccm.orrery.remote.feature.queue.domain.QueueQuestion
import dev.ccm.orrery.remote.feature.queue.domain.queueElapsed
import dev.ccm.orrery.remote.remote.command.RemoteMenuItem

class QueueCardActions(
    val onPick: (RemoteMenuItem) -> Unit,
    val onDraft: (String) -> Unit,
    val onSend: () -> Unit,
    val onReload: () -> Unit,
    val onUndoSnooze: () -> Unit,
)

@Composable
fun QueueCard(
    card: QueueCardUi,
    nowMillis: Long,
    enabled: Boolean,
    canReply: Boolean,
    actions: QueueCardActions,
    modifier: Modifier = Modifier,
) {
    val motion = Orrery.motion
    OrreryCard(modifier = modifier.fillMaxWidth().testTag("queue-card"), padding = PaddingValues(18.dp)) {
        Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            CardHeader(card, nowMillis)
            AnimatedContent(
                targetState = card.phase,
                transitionSpec = { fadeIn(motion.fast()) togetherWith fadeOut(motion.fast()) },
                label = "queue-phase",
            ) { phase -> CardBody(phase, card, enabled, canReply, actions) }
        }
    }
}

@Composable
private fun CardHeader(card: QueueCardUi, nowMillis: Long) {
    val waited = waitedText(nowMillis - card.waitingSinceMillis)
    Row(verticalAlignment = Alignment.CenterVertically) {
        AgentTile(card.agent, size = 28.dp)
        Spacer(Modifier.width(12.dp))
        Column(Modifier.weight(1f)) {
            Text(card.title, style = Orrery.type.title, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(
                text = "${card.tabName}, ${stringResource(R.string.queue_waited, waited)}",
                style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun waitedText(millis: Long): String {
    val elapsed = remember(millis / 60_000L) { queueElapsed(millis) }
    return when (elapsed.unit) {
        QueueElapsedUnit.LessThanMinute -> stringResource(R.string.duration_less_than_minute)
        QueueElapsedUnit.Minutes -> stringResource(R.string.duration_minutes, elapsed.value)
        QueueElapsedUnit.Hours -> stringResource(R.string.duration_hours, elapsed.value)
        QueueElapsedUnit.Days -> stringResource(R.string.duration_days, elapsed.value)
    }
}

@Composable
private fun CardBody(phase: QueuePhase, card: QueueCardUi, enabled: Boolean, canReply: Boolean, actions: QueueCardActions) {
    val colors = Orrery.colors
    when (phase) {
        QueuePhase.Sent -> OrreryNote(Icons.Outlined.TaskAlt, stringResource(R.string.queue_sent), colors.done, Modifier.testTag("queue-sent"))
        QueuePhase.Gone -> OrreryNote(Icons.Outlined.DesktopWindows, stringResource(R.string.queue_gone), colors.inkMuted, Modifier.testTag("queue-gone"))
        QueuePhase.Snoozed -> Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            OrreryNote(Icons.Rounded.Snooze, stringResource(R.string.queue_snoozed, card.snoozeMinutes), colors.waiting, Modifier.testTag("queue-snoozed"))
            OrreryButton(
                label = stringResource(R.string.chat_undo),
                onClick = if (enabled) actions.onUndoSnooze else null,
                kind = ButtonKind.Secondary,
                icon = Icons.Rounded.Undo,
                modifier = Modifier.testTag("queue-undo-snooze"),
            )
        }
        QueuePhase.Stale -> Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            OrreryNote(Icons.Rounded.SyncProblem, stringResource(R.string.queue_stale), colors.waiting, Modifier.testTag("queue-stale"))
            OrreryButton(
                label = stringResource(R.string.queue_stale_reload),
                onClick = actions.onReload,
                kind = ButtonKind.Secondary,
                modifier = Modifier.testTag("queue-reload"),
            )
        }
        QueuePhase.PendingUndo -> OrreryNote(
            Icons.Rounded.Schedule,
            stringResource(R.string.queue_pending, card.pickedLabel),
            colors.accentInk,
            Modifier.testTag("queue-pending"),
        )
        QueuePhase.Unsure -> Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            OrreryNote(Icons.Rounded.SyncProblem, stringResource(R.string.queue_maybe_sent), colors.waiting, Modifier.testTag("queue-unsure"))
            AskBody(card, phase, enabled, canReply, actions)
        }
        QueuePhase.Ready, QueuePhase.Sending -> AskBody(card, phase, enabled, canReply, actions)
    }
}

@Composable
private fun AskBody(card: QueueCardUi, phase: QueuePhase, enabled: Boolean, canReply: Boolean, actions: QueueCardActions) {
    val busy = phase == QueuePhase.Sending
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(questionText(card.question), style = Orrery.type.body, modifier = Modifier.testTag("queue-question"))
        Spacer(Modifier.height(8.dp))
        when {
            card.hasMenu && card.choices.isNotEmpty() -> card.choices.forEach { choice ->
                OrreryButton(
                    label = choice.item.label,
                    onClick = if (enabled && !busy) ({ actions.onPick(choice.item) }) else null,
                    kind = if (choice.primary) ButtonKind.Primary else ButtonKind.Secondary,
                    modifier = Modifier.testTag("queue-menu-${choice.item.index}"),
                )
            }
            card.hasMenu || !canReply -> Text(
                stringResource(R.string.queue_no_choice),
                style = Orrery.type.body.copy(color = Orrery.colors.inkMuted),
                modifier = Modifier.testTag("queue-no-choice"),
            )
            else -> ReplyBox(card, enabled, busy, actions)
        }
    }
}

@Composable
private fun ReplyBox(card: QueueCardUi, enabled: Boolean, busy: Boolean, actions: QueueCardActions) {
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        OrreryTextField(
            value = card.draft,
            onValueChange = actions.onDraft,
            placeholder = stringResource(R.string.queue_reply_hint),
            singleLine = false,
            maxLines = 4,
            enabled = enabled && !busy,
            modifier = Modifier.fillMaxWidth().testTag("queue-reply"),
        )
        OrreryButton(
            label = stringResource(R.string.queue_send),
            onClick = if (enabled && card.draft.trim().isNotEmpty()) actions.onSend else null,
            icon = Icons.Rounded.Send,
            loading = busy,
            modifier = Modifier.testTag("queue-send"),
        )
    }
}

@Composable
private fun questionText(question: QueueQuestion): String = when (question) {
    is QueueQuestion.Plain -> question.text
    is QueueQuestion.Wait -> when (question.waitText) {
        "permission" -> stringResource(R.string.inbox_reason_permission)
        "question" -> stringResource(R.string.inbox_reason_question)
        null, "other" -> stringResource(R.string.chip_waiting)
        else -> question.waitText
    }
}

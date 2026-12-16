package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.Snooze
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.SwipeAction
import dev.ccm.orrery.remote.core.kit.SwipeActionBox
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.queue.domain.QUEUE_DEFAULT_SNOOZE_MINUTES
import dev.ccm.orrery.remote.feature.queue.domain.QueuePhase
import dev.ccm.orrery.remote.remote.caps.QUEUE_SNOOZE_MINUTES

class QueueStageActions(
    val card: QueueCardActions,
    val onSnooze: (Int) -> Unit,
    val onSkip: () -> Unit,
    val onOpenPane: () -> Unit,
)

@Composable
fun QueueStage(
    card: QueueCardUi,
    nowMillis: Long,
    enabled: Boolean,
    cap: Boolean,
    showHint: Boolean,
    actions: QueueStageActions,
    modifier: Modifier = Modifier,
) {
    val ready = card.actionable
    val swipeable = (ready || card.phase == QueuePhase.Stale) && enabled
    val canSnooze = ready && cap && enabled
    val colors = Orrery.colors
    val snooze = if (canSnooze) {
        SwipeAction(stringResource(R.string.queue_snooze), Icons.Rounded.Snooze, colors.waiting) { actions.onSnooze(QUEUE_DEFAULT_SNOOZE_MINUTES) }
    } else {
        null
    }
    val skip = if (swipeable) SwipeAction(stringResource(R.string.queue_skip), Icons.Rounded.SkipNext, colors.inkMuted, actions.onSkip) else null
    Column(modifier.fillMaxSize().navigationBarsPadding().padding(start = 16.dp, top = 8.dp, end = 16.dp, bottom = 16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if (showHint && swipeable) {
            Text(
                text = stringResource(if (canSnooze) R.string.queue_hint else R.string.queue_hint_skip),
                style = Orrery.type.caption.copy(color = colors.inkMuted),
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth().testTag("queue-hint"),
            )
        }
        Box(Modifier.weight(1f)) {
            SwipeActionBox(start = snooze, end = skip) {
                QueueCard(card, nowMillis, enabled, cap, actions.card)
            }
        }
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
            if (canSnooze) SnoozeButton(actions.onSnooze, Modifier.weight(1f))
            OrreryButton(
                label = stringResource(R.string.queue_skip),
                onClick = if (swipeable) actions.onSkip else null,
                kind = ButtonKind.Secondary,
                modifier = Modifier.weight(1f).testTag("queue-skip"),
            )
            OrreryButton(
                label = stringResource(R.string.queue_open_pane),
                onClick = if (card.canResend || card.phase == QueuePhase.Stale) actions.onOpenPane else null,
                kind = ButtonKind.Secondary,
                modifier = Modifier.weight(1f).testTag("queue-open-pane"),
            )
        }
    }
}

@Composable
private fun SnoozeButton(onPick: (Int) -> Unit, modifier: Modifier = Modifier) {
    var open by remember { mutableStateOf(false) }
    Box(modifier) {
        OrreryButton(
            label = stringResource(R.string.queue_snooze),
            onClick = { open = true },
            kind = ButtonKind.Secondary,
            icon = Icons.Rounded.Snooze,
            modifier = Modifier.testTag("queue-snooze"),
        )
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            QUEUE_SNOOZE_MINUTES.forEach { minutes ->
                DropdownMenuItem(
                    text = { Text(if (minutes == 60) stringResource(R.string.queue_snooze_hour) else stringResource(R.string.queue_snooze_minutes, minutes)) },
                    onClick = {
                        open = false
                        onPick(minutes)
                    },
                    modifier = Modifier.testTag("queue-snooze-$minutes"),
                )
            }
        }
    }
}

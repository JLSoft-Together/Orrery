package dev.ccm.orrery.remote.feature.queue.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.TaskAlt
import androidx.compose.material3.Icon
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.CalmConnectionBanner
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.actions.api.DangerConfirmHost
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost

@Composable
fun QueueScreen(
    vm: QueueViewModel,
    onBack: () -> Unit,
    onOpenPane: (QueueCardUi, Boolean) -> Unit,
    modifier: Modifier = Modifier,
    nowClock: () -> Long = System::currentTimeMillis,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    val now by rememberNowMillis(true, nowClock)
    val motion = Orrery.motion
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            OrreryTopBar(
                title = stringResource(R.string.queue_title),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    if (ui.current != null) {
                        Text(
                            text = stringResource(R.string.queue_counter, ui.position, ui.total),
                            style = Orrery.type.button.copy(color = Orrery.colors.inkMuted),
                            modifier = Modifier.padding(end = 12.dp).testTag("queue-counter"),
                        )
                    }
                },
            )
            CalmConnectionBanner("queue", ui.link, nowClock, vm::retry, Modifier.padding(horizontal = 16.dp))
            AnimatedContent(
                targetState = ui.current,
                contentKey = { it?.id ?: DONE },
                transitionSpec = { fadeIn(motion.base()) togetherWith fadeOut(motion.fast()) },
                modifier = Modifier.weight(1f),
                label = "queue-stage",
            ) { card ->
                if (card == null) {
                    QueueDone(ui, onReview = vm::reviewSkipped, onBack = onBack)
                } else {
                    val stage = remember(vm, card.id) { stageActions(vm, card, onOpenPane, { ui.chatEnabled }) }
                    QueueStage(card, now, ui.enabled, ui.cap, ui.hintShown, stage)
                }
            }
        }
        Column(Modifier.align(Alignment.BottomCenter)) {
            MenuUndoHost(vm.answerer)
            OrreryToastHost(snack)
        }
        DangerConfirmHost(vm.danger)
    }
}

private const val DONE = -1

private fun stageActions(
    vm: QueueViewModel,
    card: QueueCardUi,
    onOpenPane: (QueueCardUi, Boolean) -> Unit,
    chatEnabled: () -> Boolean,
) = QueueStageActions(
    card = QueueCardActions(
        onPick = { vm.pick(card, it) },
        onDraft = { vm.setDraft(card, it) },
        onSend = { vm.send(card) },
        onReload = { vm.reload(card) },
        onUndoSnooze = { vm.undoSnooze(card) },
    ),
    onSnooze = { vm.snooze(card, it) },
    onSkip = { vm.skip(card) },
    onOpenPane = { onOpenPane(card, chatEnabled()) },
)

@Composable
private fun QueueDone(ui: QueueUi, onReview: () -> Unit, onBack: () -> Unit) {
    if (!ui.synced) {
        SkeletonRows(Modifier.testTag("queue-loading"))
        return
    }
    QueueDoneContent(ui.skipped, onReview, onBack)
}

@Composable
fun QueueDoneContent(skipped: Int, onReview: () -> Unit, onBack: () -> Unit, modifier: Modifier = Modifier) {
    EmptyState(
        title = stringResource(R.string.queue_done),
        modifier = modifier.testTag("queue-done"),
        body = if (skipped > 0) stringResource(R.string.queue_skipped_count, skipped) else null,
        art = { Icon(Icons.Outlined.TaskAlt, contentDescription = null, tint = Orrery.colors.done, modifier = Modifier.padding(8.dp)) },
    ) {
        if (skipped > 0) {
            OrreryButton(
                label = stringResource(R.string.queue_review),
                onClick = onReview,
                kind = ButtonKind.Secondary,
                expand = false,
                modifier = Modifier.testTag("queue-review"),
            )
        }
        OrreryButton(label = stringResource(R.string.queue_back), onClick = onBack, expand = false, modifier = Modifier.testTag("queue-back"))
    }
}

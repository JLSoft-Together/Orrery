package dev.ccm.orrery.remote.feature.lock.ui

import androidx.compose.animation.AnimatedContent
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Fingerprint
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.FadeIn
import dev.ccm.orrery.remote.core.kit.OrbitMark
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.shake
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.command.AuthOutcome

@Immutable
data class LockScreenState(
    val busy: Boolean,
    val last: AuthOutcome?,
    val confirming: Boolean,
    val shakes: Int,
)

@Immutable
class LockScreenActions(
    val onUnlock: () -> Unit,
    val onOpenSecurity: () -> Unit,
    val onAskTurnOff: () -> Unit,
    val onTurnOff: () -> Unit,
    val onCancelTurnOff: () -> Unit,
)

@Composable
fun LockScreen(state: LockScreenState, actions: LockScreenActions, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val missing = state.last == AuthOutcome.NotAvailable
    val message = when {
        state.confirming -> R.string.lock_turn_off_warn
        state.last == AuthOutcome.Cancelled -> R.string.lock_cancelled
        state.last == AuthOutcome.Failed -> R.string.lock_failed
        missing -> R.string.lock_no_credentials
        else -> R.string.lock_body
    }
    Box(
        modifier
            .fillMaxSize()
            .background(colors.canvas)
            .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent() } }
            .safeDrawingPadding()
            .testTag("lock-screen"),
        contentAlignment = Alignment.Center,
    ) {
        FadeIn {
            Column(
                Modifier
                    .widthIn(max = 420.dp)
                    .verticalScroll(rememberScrollState())
                    .padding(Orrery.spacing.xxl),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                OrbitMark(Modifier.shake(state.shakes), size = 112.dp)
                Spacer(Modifier.height(24.dp))
                Text(stringResource(R.string.lock_title), style = Orrery.type.title, textAlign = TextAlign.Center)
                Spacer(Modifier.height(10.dp))
                Text(
                    stringResource(message),
                    style = Orrery.type.body.copy(color = colors.inkMuted),
                    textAlign = TextAlign.Center,
                    modifier = Modifier.testTag("lock-message"),
                )
                Spacer(Modifier.height(Orrery.spacing.xxl))
                if (state.confirming) {
                    ConfirmOff(actions)
                } else {
                    UnlockBlock(state.busy, missing, actions)
                }
            }
        }
    }
}

@Composable
private fun ConfirmOff(actions: LockScreenActions) {
    Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(Orrery.spacing.sm)) {
        OrreryButton(stringResource(R.string.lock_turn_off), actions.onTurnOff, Modifier.testTag("lock-turn-off-confirm"), kind = ButtonKind.Danger)
        OrreryButton(stringResource(R.string.cancel), actions.onCancelTurnOff, Modifier.testTag("lock-turn-off-cancel"), kind = ButtonKind.Ghost)
    }
}

@Composable
private fun UnlockBlock(busy: Boolean, missing: Boolean, actions: LockScreenActions) {
    val colors = Orrery.colors
    Column(horizontalAlignment = Alignment.CenterHorizontally, modifier = Modifier.fillMaxWidth()) {
        Box(
            Modifier
                .size(76.dp)
                .clip(CircleShape)
                .background(colors.selection)
                .border(BorderStroke(1.dp, colors.accent.copy(alpha = 0.55f)), CircleShape)
                .clickable(enabled = !busy, role = Role.Button, onClick = actions.onUnlock)
                .testTag("lock-unlock"),
            contentAlignment = Alignment.Center,
        ) {
            AnimatedContent(busy, label = "lock-busy") { running ->
                if (running) {
                    CircularProgressIndicator(Modifier.size(28.dp), color = colors.accent, strokeWidth = 2.5.dp)
                } else {
                    Icon(Icons.Rounded.Fingerprint, contentDescription = null, tint = colors.accent, modifier = Modifier.size(40.dp))
                }
            }
        }
        Spacer(Modifier.height(10.dp))
        Text(stringResource(R.string.lock_unlock), style = Orrery.type.titleSmall)
        if (missing) {
            Spacer(Modifier.height(Orrery.spacing.lg))
            OrreryButton(stringResource(R.string.lock_open_security), actions.onOpenSecurity, Modifier.testTag("lock-open-security"), kind = ButtonKind.Secondary)
            Spacer(Modifier.height(Orrery.spacing.sm))
            OrreryButton(stringResource(R.string.lock_turn_off), actions.onAskTurnOff, Modifier.testTag("lock-turn-off"), kind = ButtonKind.Ghost)
        }
    }
}

@Composable
fun LockCover(modifier: Modifier = Modifier) {
    Box(
        modifier
            .fillMaxSize()
            .background(Orrery.colors.surface)
            .pointerInput(Unit) { awaitPointerEventScope { while (true) awaitPointerEvent() } }
            .testTag("lock-cover"),
        contentAlignment = Alignment.Center,
    ) {
        Icon(Icons.Rounded.Lock, contentDescription = null, tint = Orrery.colors.accent, modifier = Modifier.size(48.dp))
    }
}

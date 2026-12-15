package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.automirrored.rounded.ArrowForward
import androidx.compose.material.icons.automirrored.rounded.KeyboardReturn
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.KeyCap
import dev.ccm.orrery.remote.core.kit.KeyCapState
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKey
import dev.ccm.orrery.remote.feature.terminal.domain.ExtraKeysLayout
import dev.ccm.orrery.remote.feature.terminal.domain.ModState
import dev.ccm.orrery.remote.feature.terminal.domain.RepeatPlan
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private fun iconOf(key: ExtraKey): ImageVector? = when (key) {
    ExtraKey.Up -> Icons.Rounded.ArrowUpward
    ExtraKey.Down -> Icons.Rounded.ArrowDownward
    ExtraKey.Left -> Icons.AutoMirrored.Rounded.ArrowBack
    ExtraKey.Right -> Icons.AutoMirrored.Rounded.ArrowForward
    ExtraKey.Enter -> Icons.AutoMirrored.Rounded.KeyboardReturn
    else -> null
}

private fun capState(mod: ModState?): KeyCapState = when (mod) {
    ModState.Once -> KeyCapState.Armed
    ModState.Locked -> KeyCapState.Locked
    else -> KeyCapState.Plain
}

@Composable
private fun Modifier.repeatingPress(enabled: Boolean, plan: RepeatPlan, onFire: () -> Unit): Modifier {
    val fire = rememberUpdatedState(onFire)
    val scope = rememberCoroutineScope()
    return this
        .semantics { onClick { fire.value(); true } }
        .pointerInput(enabled, plan) {
            if (!enabled) return@pointerInput
            awaitEachGesture {
                awaitFirstDown(requireUnconsumed = false)
                fire.value()
                val job = scope.launch {
                    delay(plan.firstDelayMillis)
                    var count = 0
                    while (true) {
                        fire.value()
                        count++
                        delay(plan.delayAfter(count))
                    }
                }
                waitForUpOrCancellation()
                job.cancel()
            }
        }
}

@Composable
private fun KeyButton(key: ExtraKey, mods: StickyMods, enabled: Boolean, width: Float, onKey: (ExtraKey) -> Unit, onHaptic: () -> Unit) {
    val mod = when (key) {
        ExtraKey.Ctrl -> mods.ctrl
        ExtraKey.Alt -> mods.alt
        else -> null
    }
    val press = { onKey(key) }
    val base = Modifier.width(width.dp).testTag("key-${key.id}")
    if (key.repeats) {
        KeyCap(
            description = key.id,
            label = key.label,
            icon = iconOf(key),
            onClick = if (enabled) ({}) else null,
            modifier = base.repeatingPress(enabled, RepeatPlan.Default) {
                onHaptic()
                press()
            },
        )
    } else {
        KeyCap(
            description = key.id,
            label = key.label,
            icon = iconOf(key),
            state = capState(mod),
            toggle = mod != null,
            onClick = if (enabled) ({ onHaptic(); press() }) else null,
            modifier = base,
        )
    }
}

@Composable
fun ExtraKeysRow(
    keys: List<ExtraKey>,
    mods: StickyMods,
    enabled: Boolean,
    onKey: (ExtraKey) -> Unit,
    onEdit: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val haptics = LocalHapticFeedback.current
    val buzz = { haptics.performHapticFeedback(HapticFeedbackType.TextHandleMove) }
    val editWidth = 44f
    BoxWithConstraints(modifier.fillMaxWidth().height(ExtraKeysLayout.HEIGHT.dp)) {
        val layout = ExtraKeysLayout.of(maxWidth.value, keys, tail = editWidth + ExtraKeysLayout.GAP)
        Row(
            Modifier.fillMaxWidth().padding(horizontal = ExtraKeysLayout.SIDE.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Row(
                Modifier.width(layout.listWidth.dp).horizontalScroll(rememberScrollState()).testTag("keys-scroll"),
                horizontalArrangement = Arrangement.spacedBy(ExtraKeysLayout.GAP.dp),
            ) {
                for (key in keys) KeyButton(key, mods, enabled, ExtraKeysLayout.widthOf(key), onKey, buzz)
                KeyCap(
                    description = stringResource(R.string.keys_customize),
                    icon = Icons.Rounded.Tune,
                    onClick = onEdit,
                    modifier = Modifier.width(editWidth.dp).testTag("keys-edit"),
                )
            }
            if (layout.more) {
                Box(Modifier.width(ExtraKeysLayout.MORE_WIDTH.dp), contentAlignment = Alignment.Center) {
                    Icon(Icons.Rounded.ChevronRight, contentDescription = null, modifier = Modifier.size(18.dp), tint = Orrery.colors.inkFaint)
                }
            }
            Spacer(Modifier.weight(1f))
            Row(horizontalArrangement = Arrangement.spacedBy(ExtraKeysLayout.ARROW_GAP.dp)) {
                for (key in ExtraKey.FIXED) KeyButton(key, mods, enabled, ExtraKeysLayout.ARROW_WIDTH, onKey, buzz)
            }
        }
    }
}

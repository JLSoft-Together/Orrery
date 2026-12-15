package dev.ccm.orrery.remote.feature.lock.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Lock
import androidx.compose.material.icons.rounded.Schedule
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.OrrerySegmented
import dev.ccm.orrery.remote.core.kit.SettingsDivider
import dev.ccm.orrery.remote.core.kit.SettingsGroup
import dev.ccm.orrery.remote.core.kit.SwitchRow
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.lock.domain.LockTimeout

@Immutable
data class LockControlsState(
    val enabled: Boolean,
    val timeout: LockTimeout,
    val busy: Boolean,
    val note: Int? = null,
    val askTurnOff: Boolean = false,
)

@Immutable
class LockControlsActions(
    val onEnabled: (Boolean) -> Unit,
    val onTimeout: (LockTimeout) -> Unit,
    val onConfirmTurnOff: () -> Unit,
    val onCancelTurnOff: () -> Unit,
)

@Composable
fun LockControls(state: LockControlsState, actions: LockControlsActions, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth()) {
        SettingsGroup {
            SwitchRow(
                title = stringResource(R.string.lock_switch),
                subtitle = stringResource(R.string.lock_switch_hint),
                checked = state.enabled,
                onChange = actions.onEnabled,
                icon = Icons.Rounded.Lock,
                enabled = !state.busy,
                modifier = Modifier.testTag("lock-switch"),
            )
            SettingsDivider()
            Column(Modifier.padding(start = Orrery.spacing.lg, end = Orrery.spacing.lg, top = Orrery.spacing.md, bottom = 14.dp)) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Rounded.Schedule, contentDescription = null, tint = Orrery.colors.accentInk, modifier = Modifier.size(20.dp))
                    Spacer(Modifier.width(Orrery.spacing.md))
                    Text(stringResource(R.string.lock_after), style = Orrery.type.titleSmall)
                }
                Spacer(Modifier.height(10.dp))
                val labels = listOf(
                    stringResource(R.string.lock_short_every),
                    stringResource(R.string.lock_short_minutes15),
                    stringResource(R.string.lock_short_hour1),
                    stringResource(R.string.lock_short_hours4),
                )
                val active = state.enabled && !state.busy
                OrrerySegmented(
                    labels = labels,
                    index = state.timeout.ordinal,
                    onChange = { if (active) actions.onTimeout(LockTimeout.entries[it]) },
                    modifier = Modifier.alpha(if (state.enabled) 1f else 0.45f),
                    tagPrefix = "lock-timeout",
                )
            }
        }
        state.note?.let {
            Text(
                stringResource(it),
                style = Orrery.type.caption.copy(color = Orrery.colors.error),
                modifier = Modifier.padding(top = Orrery.spacing.sm).testTag("lock-note"),
            )
        }
    }
    if (state.askTurnOff) {
        ConfirmDialog(
            title = stringResource(R.string.lock_turn_off_title),
            body = stringResource(R.string.lock_no_credentials) + "\n\n" + stringResource(R.string.lock_turn_off_warn),
            confirmLabel = stringResource(R.string.lock_turn_off),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = actions.onConfirmTurnOff,
            onDismiss = actions.onCancelTurnOff,
            danger = true,
        )
    }
}

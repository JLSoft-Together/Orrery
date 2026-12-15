package dev.ccm.orrery.remote.feature.push.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.CheckCircle
import androidx.compose.material.icons.outlined.ErrorOutline
import androidx.compose.material.icons.outlined.Notifications
import androidx.compose.material.icons.outlined.NotificationsActive
import androidx.compose.material.icons.outlined.NotificationsOff
import androidx.compose.material.icons.outlined.NotificationsPaused
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.SettingsDivider
import dev.ccm.orrery.remote.core.kit.SettingsGroup
import dev.ccm.orrery.remote.core.kit.SettingsRow
import dev.ccm.orrery.remote.core.kit.SwitchRow
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.push.domain.PushState

@Immutable
data class PushUi(
    val state: PushState,
    val busy: Boolean = false,
    val note: Int? = null,
    val askPause: Boolean = false,
    val pausedLabel: String? = null,
)

@Immutable
class PushActions(
    val onEnabled: (Boolean) -> Unit,
    val onGroup: (String, Boolean) -> Unit,
    val onContent: (Boolean) -> Unit,
    val onAskPause: () -> Unit,
    val onPause: () -> Unit,
    val onCancelPause: () -> Unit,
    val onResume: () -> Unit,
)

@Composable
fun PushSettings(ui: PushUi, actions: PushActions, modifier: Modifier = Modifier) {
    val s = ui.state
    Column(modifier.fillMaxWidth()) {
        SectionLabel(stringResource(R.string.push_title))
        if (!s.configured || !s.usable) {
            SettingsGroup {
                SettingsRow(
                    title = stringResource(R.string.push_title),
                    subtitle = stringResource(if (!s.configured) R.string.push_not_set_up else R.string.push_foreign),
                    icon = Icons.Outlined.NotificationsOff,
                    modifier = Modifier.testTag(if (!s.configured) "push-not-set-up" else "push-foreign"),
                )
            }
            return@Column
        }
        val subtitle = when {
            s.revoked -> R.string.push_revoked
            s.error != null -> R.string.push_unavailable
            s.foreign > 0 -> R.string.push_foreign
            else -> R.string.push_hint
        }
        SettingsGroup {
            SwitchRow(
                title = stringResource(R.string.push_title),
                subtitle = stringResource(subtitle),
                checked = s.enabled,
                onChange = actions.onEnabled,
                icon = Icons.Outlined.Notifications,
                enabled = !ui.busy,
                modifier = Modifier.testTag("push-switch"),
            )
            if (s.enabled) {
                val groups = listOf(
                    Triple("waiting", Icons.Outlined.NotificationsActive, R.string.push_group_waiting),
                    Triple("done", Icons.Outlined.CheckCircle, R.string.push_group_done),
                    Triple("error", Icons.Outlined.ErrorOutline, R.string.push_group_error),
                )
                for ((group, icon, label) in groups) {
                    SettingsDivider()
                    SwitchRow(
                        title = stringResource(label),
                        checked = group !in s.muted,
                        onChange = { actions.onGroup(group, it) },
                        icon = icon,
                        modifier = Modifier.testTag("push-group-$group"),
                    )
                }
                SettingsDivider()
                SwitchRow(
                    title = stringResource(R.string.push_content),
                    subtitle = stringResource(R.string.push_content_hint),
                    checked = s.content,
                    onChange = actions.onContent,
                    icon = Icons.Outlined.Visibility,
                    modifier = Modifier.testTag("push-content"),
                )
                SettingsDivider()
                PauseRow(ui, actions)
            }
        }
        ui.note?.let {
            Text(
                stringResource(it),
                style = Orrery.type.caption.copy(color = Orrery.colors.error),
                modifier = Modifier.padding(top = Orrery.spacing.sm).testTag("push-note"),
            )
        }
    }
    if (ui.askPause) {
        ConfirmDialog(
            title = stringResource(R.string.push_pause_title),
            body = stringResource(R.string.push_pause_body),
            confirmLabel = stringResource(R.string.push_pause_action),
            cancelLabel = stringResource(R.string.push_pause_cancel),
            onConfirm = actions.onPause,
            onDismiss = actions.onCancelPause,
        )
    }
}

@Composable
private fun PauseRow(ui: PushUi, actions: PushActions) {
    val paused = ui.pausedLabel
    if (paused != null) {
        SettingsRow(
            title = stringResource(R.string.push_paused_title, paused),
            subtitle = stringResource(R.string.push_resume_body),
            icon = Icons.Outlined.NotificationsPaused,
            value = stringResource(R.string.push_resume_action),
            onClick = actions.onResume,
            modifier = Modifier.testTag("push-resume"),
        )
    } else {
        SettingsRow(
            title = stringResource(R.string.push_pause_title),
            icon = Icons.Outlined.NotificationsPaused,
            onClick = actions.onAskPause,
            modifier = Modifier.testTag("push-pause"),
        )
    }
}

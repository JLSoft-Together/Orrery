package dev.ccm.orrery.remote.feature.sleep.ui

import android.text.format.DateFormat
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Bedtime
import androidx.compose.material.icons.outlined.NightsStay
import androidx.compose.material.icons.outlined.NotificationsActive
import androidx.compose.material.icons.outlined.WbSunny
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.TimePicker
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryDialog
import dev.ccm.orrery.remote.core.kit.SettingsDivider
import dev.ccm.orrery.remote.core.kit.SettingsGroup
import dev.ccm.orrery.remote.core.kit.SettingsRow
import dev.ccm.orrery.remote.core.kit.SwitchRow
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import java.util.Locale

private enum class Edge { Start, End }

fun minuteLabel(minute: Int, is24: Boolean): String {
    val h = minute / 60
    val m = minute % 60
    if (is24) return String.format(Locale.ROOT, "%02d:%02d", h, m)
    val hour = if (h % 12 == 0) 12 else h % 12
    return String.format(Locale.ROOT, "%d:%02d %s", hour, m, if (h < 12) "AM" else "PM")
}

@Composable
fun SleepTile(config: SleepConfig, onChange: (SleepConfig) -> Unit, modifier: Modifier = Modifier, is24: Boolean = DateFormat.is24HourFormat(LocalContext.current)) {
    var editing by rememberSaveable { mutableStateOf<String?>(null) }
    Column(modifier.fillMaxWidth()) {
        SettingsGroup {
            SwitchRow(
                title = stringResource(R.string.sleep_title),
                subtitle = stringResource(R.string.sleep_hint),
                checked = config.enabled,
                onChange = { onChange(config.copy(enabled = it)) },
                icon = Icons.Outlined.Bedtime,
                modifier = Modifier.testTag("sleep-switch"),
            )
            if (config.enabled) {
                SettingsDivider()
                SettingsRow(
                    title = stringResource(R.string.sleep_start),
                    value = minuteLabel(config.startMin, is24),
                    icon = Icons.Outlined.NightsStay,
                    onClick = { editing = Edge.Start.name },
                    modifier = Modifier.testTag("sleep-start"),
                )
                SettingsDivider()
                SettingsRow(
                    title = stringResource(R.string.sleep_end),
                    value = minuteLabel(config.endMin, is24),
                    icon = Icons.Outlined.WbSunny,
                    onClick = { editing = Edge.End.name },
                    modifier = Modifier.testTag("sleep-end"),
                )
                SettingsDivider()
                SwitchRow(
                    title = stringResource(R.string.sleep_keep_waiting),
                    checked = config.keepWaiting,
                    onChange = { onChange(config.copy(keepWaiting = it)) },
                    icon = Icons.Outlined.NotificationsActive,
                    modifier = Modifier.testTag("sleep-keep-waiting"),
                )
                SettingsDivider()
                SwitchRow(
                    title = stringResource(R.string.sleep_keep_error),
                    checked = config.keepError,
                    onChange = { onChange(config.copy(keepError = it)) },
                    icon = Icons.Rounded.ErrorOutline,
                    modifier = Modifier.testTag("sleep-keep-error"),
                )
            }
        }
    }
    val edge = editing?.let { Edge.valueOf(it) }
    if (edge != null) {
        val initial = if (edge == Edge.Start) config.startMin else config.endMin
        TimeDialog(
            title = stringResource(if (edge == Edge.Start) R.string.sleep_start else R.string.sleep_end),
            initial = initial,
            is24 = is24,
            onPick = { minute ->
                editing = null
                onChange(if (edge == Edge.Start) config.copy(startMin = minute) else config.copy(endMin = minute))
            },
            onDismiss = { editing = null },
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun TimeDialog(title: String, initial: Int, is24: Boolean, onPick: (Int) -> Unit, onDismiss: () -> Unit) {
    val state = rememberTimePickerState(initialHour = initial / 60, initialMinute = initial % 60, is24Hour = is24)
    OrreryDialog(
        onDismiss = onDismiss,
        title = title,
        content = { TimePicker(state) },
        actions = {
            OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false)
            OrreryButton(label = stringResource(R.string.save), onClick = { onPick(state.hour * 60 + state.minute) }, expand = false, modifier = Modifier.testTag("sleep-time-ok"))
        },
    )
}

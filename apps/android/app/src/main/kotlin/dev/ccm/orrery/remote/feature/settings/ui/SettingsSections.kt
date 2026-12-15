package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.DarkMode
import androidx.compose.material.icons.outlined.Notifications
import androidx.compose.material.icons.outlined.Visibility
import androidx.compose.material.icons.rounded.Computer
import androidx.compose.material.icons.rounded.DesktopWindows
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Public
import androidx.compose.material.icons.rounded.TextFields
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.ui.Alignment
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.Choice
import dev.ccm.orrery.remote.core.kit.ChoiceSheet
import dev.ccm.orrery.remote.core.kit.LinkPill
import dev.ccm.orrery.remote.core.kit.OrreryChip
import dev.ccm.orrery.remote.core.kit.ChipTone
import dev.ccm.orrery.remote.core.kit.OrrerySegmented
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.kit.SettingsDivider
import dev.ccm.orrery.remote.core.kit.SettingsGroup
import dev.ccm.orrery.remote.core.kit.SettingsRow
import dev.ccm.orrery.remote.core.kit.SwitchRow
import dev.ccm.orrery.remote.core.kit.linkLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.settings.domain.LANGUAGE_CHOICES
import dev.ccm.orrery.remote.feature.settings.domain.LookPrefs
import dev.ccm.orrery.remote.feature.settings.domain.PairedRow
import dev.ccm.orrery.remote.feature.settings.domain.TEXT_SCALE_STEPS
import dev.ccm.orrery.remote.feature.settings.domain.THEME_CHOICES
import dev.ccm.orrery.remote.feature.settings.domain.nearestScaleIndex

private enum class Picker { Language, Theme }

@Composable
fun AppearanceSection(look: LookPrefs, actions: SettingsActions) {
    var picker by rememberSaveable { mutableStateOf<Picker?>(null) }
    SectionLabel(stringResource(R.string.settings_appearance))
    SettingsGroup {
        SettingsRow(
            title = stringResource(R.string.settings_language),
            value = languageLabel(look.language, look.followDesktop),
            icon = Icons.Rounded.Language,
            onClick = { picker = Picker.Language },
            modifier = Modifier.testTag("settings-language"),
        )
        SettingsDivider()
        SettingsRow(
            title = stringResource(R.string.settings_theme),
            value = themeLabel(look.theme, look.followDesktop),
            icon = Icons.Outlined.DarkMode,
            onClick = { picker = Picker.Theme },
            modifier = Modifier.testTag("settings-theme"),
        )
        SettingsDivider()
        SettingsRow(title = stringResource(R.string.settings_text_size), icon = Icons.Rounded.TextFields, chevron = false)
        Column(Modifier.padding(start = Orrery.spacing.lg, end = Orrery.spacing.lg, bottom = Orrery.spacing.md)) {
            OrrerySegmented(
                labels = TEXT_SCALE_STEPS.map { "${(it * 100).toInt()}%" },
                index = nearestScaleIndex(look.textScale),
                onChange = { actions.onTextScale(TEXT_SCALE_STEPS[it]) },
                tagPrefix = "text-scale",
            )
        }
        SettingsDivider()
        SwitchRow(
            title = stringResource(R.string.settings_follow_desktop),
            subtitle = stringResource(R.string.settings_follow_desktop_hint),
            icon = Icons.Rounded.DesktopWindows,
            checked = look.followDesktop,
            onChange = actions.onFollow,
            modifier = Modifier.testTag("settings-follow-desktop"),
        )
    }
    when (picker) {
        Picker.Language -> ChoiceSheet(
            title = stringResource(R.string.settings_language),
            choices = LANGUAGE_CHOICES.map { Choice(it, languageLabel(it, look.followDesktop)) },
            selected = look.language,
            onPick = { picker = null; if (it != look.language) actions.onLanguage(it) },
            onDismiss = { picker = null },
        )
        Picker.Theme -> ChoiceSheet(
            title = stringResource(R.string.settings_theme),
            choices = THEME_CHOICES.map { Choice(it, themeLabel(it, look.followDesktop)) },
            selected = look.theme,
            onPick = { picker = null; if (it != look.theme) actions.onTheme(it) },
            onDismiss = { picker = null },
        )
        null -> Unit
    }
}

@Composable
fun PushSection() {
    SectionLabel(stringResource(R.string.push_title))
    SettingsGroup {
        SwitchRow(
            title = stringResource(R.string.push_title),
            subtitle = stringResource(R.string.settings_push_later),
            icon = Icons.Outlined.Notifications,
            checked = false,
            onChange = {},
            enabled = false,
            modifier = Modifier.testTag("settings-push"),
        )
        SettingsDivider()
        SwitchRow(
            title = stringResource(R.string.push_content),
            subtitle = stringResource(R.string.push_content_hint),
            icon = Icons.Outlined.Visibility,
            checked = false,
            onChange = {},
            enabled = false,
        )
    }
}

@Composable
fun ConnectionSection(current: PairedRow) {
    SectionLabel(stringResource(R.string.settings_connection))
    SettingsGroup {
        SettingsRow(
            title = stringResource(R.string.settings_connection_status),
            icon = Icons.Rounded.Computer,
            trailing = { LinkPill(current.link) },
            modifier = Modifier.testTag("settings-link"),
        )
        SettingsDivider()
        SettingsRow(
            title = stringResource(R.string.settings_role),
            value = roleLabel(current.role),
            icon = Icons.Outlined.Visibility,
            modifier = Modifier.testTag("settings-role"),
        )
    }
}

@Composable
fun MachinesSection(machines: List<PairedRow>, onForget: (String) -> Unit) {
    if (machines.isEmpty()) return
    SectionLabel(stringResource(R.string.settings_machines), count = machines.size)
    SettingsGroup {
        machines.forEachIndexed { index, row ->
            if (index > 0) SettingsDivider()
            SettingsRow(
                title = row.name,
                subtitle = if (row.revoked) stringResource(R.string.link_revoked) else linkLabel(row.link),
                icon = Icons.Rounded.Computer,
                chevron = false,
                onClick = { onForget(row.id) },
                trailing = {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Orrery.spacing.sm)) {
                        if (row.current) OrreryChip(ChipTone.Accent, stringResource(R.string.switch_machine_current), dense = true)
                        Icon(Icons.Outlined.DeleteOutline, contentDescription = stringResource(R.string.remove_machine), tint = Orrery.colors.error)
                    }
                },
                modifier = Modifier.testTag("paired-${row.id}"),
            )
        }
    }
}

@Composable
fun AboutSection(versionName: String, machineName: String?) {
    SectionLabel(stringResource(R.string.settings_about))
    SettingsGroup {
        SettingsRow(
            title = stringResource(R.string.settings_app_name),
            subtitle = stringResource(R.string.settings_app_hint),
            icon = Icons.Rounded.Public,
        )
        SettingsDivider()
        SettingsRow(
            title = stringResource(R.string.settings_version),
            value = versionName,
            icon = Icons.Rounded.Info,
            modifier = Modifier.testTag("settings-version"),
        )
        if (machineName != null) {
            SettingsDivider()
            SettingsRow(title = stringResource(R.string.settings_machine), value = machineName, icon = Icons.Rounded.Computer)
        }
    }
}

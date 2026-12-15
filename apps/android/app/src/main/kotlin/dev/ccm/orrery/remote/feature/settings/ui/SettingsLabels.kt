package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.remote.role.DeviceRole

@Composable
fun themeLabel(key: String, follow: Boolean): String = when (key) {
    "system" -> stringResource(R.string.settings_theme_system)
    "light" -> stringResource(R.string.settings_theme_light)
    "dark" -> stringResource(R.string.settings_theme_dark)
    else -> stringResource(if (follow) R.string.settings_follows_machine else R.string.settings_follows_phone)
}

@Composable
fun languageLabel(key: String, follow: Boolean): String = when (key) {
    "vi" -> "Tiếng Việt"
    "en" -> "English"
    else -> stringResource(if (follow) R.string.settings_follows_machine else R.string.settings_follows_phone)
}

@Composable
fun roleLabel(role: DeviceRole?): String = when (role) {
    DeviceRole.Full -> stringResource(R.string.settings_role_full)
    DeviceRole.Chat -> stringResource(R.string.settings_role_chat)
    DeviceRole.View -> stringResource(R.string.settings_role_view)
    null -> stringResource(R.string.settings_role_unknown)
}

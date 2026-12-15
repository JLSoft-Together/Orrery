package dev.ccm.orrery.remote.feature.settings.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConfirmDialog
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SectionLabel
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.settings.api.SettingsExtras

@Immutable
class SettingsActions(
    val onTheme: (String) -> Unit,
    val onLanguage: (String) -> Unit,
    val onFollow: (Boolean) -> Unit,
    val onTextScale: (Float) -> Unit,
    val onAskForget: (String) -> Unit,
    val onCancelForget: () -> Unit,
    val onConfirmForget: () -> Unit,
)

@Composable
fun SettingsScreen(
    state: SettingsUiState,
    actions: SettingsActions,
    extras: SettingsExtras,
    versionName: String,
    modifier: Modifier = Modifier,
    machineId: String = "",
) {
    Column(modifier.fillMaxSize()) {
        OrreryTopBar(title = stringResource(R.string.settings_title))
        Column(
            Modifier
                .weight(1f)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = Orrery.shape.pad)
                .padding(bottom = Orrery.spacing.xxl)
                .testTag("settings-list"),
        ) {
            extras.security?.let {
                SectionLabel(stringResource(R.string.settings_security))
                it()
            }
            extras.push?.invoke(machineId) ?: PushSection()
            extras.sleep?.let {
                Spacer(Modifier.height(Orrery.spacing.md))
                it()
            }
            AppearanceSection(state.look, actions)
            val current = state.machines.firstOrNull { it.current }
            if (current != null) ConnectionSection(current)
            MachinesSection(state.machines, actions.onAskForget)
            extras.update?.let {
                SectionLabel(stringResource(R.string.upd_title))
                it()
            }
            AboutSection(versionName, current?.name)
        }
    }
    state.forgetTarget?.let { target ->
        ConfirmDialog(
            title = stringResource(R.string.forget_title, target.name),
            body = stringResource(R.string.forget_body),
            confirmLabel = stringResource(R.string.forget),
            cancelLabel = stringResource(R.string.cancel),
            onConfirm = actions.onConfirmForget,
            onDismiss = actions.onCancelForget,
            danger = true,
        )
    }
}

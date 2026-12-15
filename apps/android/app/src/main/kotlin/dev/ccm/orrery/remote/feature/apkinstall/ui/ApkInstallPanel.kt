package dev.ccm.orrery.remote.feature.apkinstall.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkInstallState
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase

@Composable
private fun panelStatus(s: ApkInstallState): String? = when (s.phase) {
    ApkPhase.Idle -> null
    ApkPhase.Downloading -> s.fraction?.let { stringResource(R.string.upd_downloading, (it * 100).toInt()) } ?: stringResource(R.string.apk_downloading)
    ApkPhase.Verifying -> stringResource(R.string.apk_verifying)
    ApkPhase.Installing -> stringResource(R.string.apk_installing)
    ApkPhase.Started -> stringResource(R.string.apk_started)
    ApkPhase.NeedPermission -> stringResource(R.string.apk_need_permission)
    ApkPhase.Failed -> when (s.error ?: ApkError.Interrupted) {
        ApkError.Space -> stringResource(R.string.apk_err_space)
        ApkError.Size -> stringResource(R.string.apk_err_size)
        ApkError.Sha -> stringResource(R.string.apk_err_sha)
        ApkError.InstallFailed -> stringResource(R.string.apk_err_install)
        ApkError.Interrupted -> stringResource(R.string.apk_err_interrupted)
        ApkError.Permission -> stringResource(R.string.apk_need_permission)
        ApkError.Expired, ApkError.Lan, ApkError.Relay, ApkError.Invalid -> stringResource(R.string.upd_err_network)
    }
}

@Composable
fun ApkInstallPanel(state: ApkInstallState, actions: ApkSheetActions, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val failed = state.phase == ApkPhase.Failed
    val status = panelStatus(state)
    Column(modifier.fillMaxWidth().testTag("upd-panel"), verticalArrangement = Arrangement.spacedBy(Orrery.spacing.sm)) {
        if (state.busy) {
            val f = state.fraction
            if (state.phase == ApkPhase.Downloading && f != null) {
                LinearProgressIndicator(progress = { f }, color = colors.accent, trackColor = colors.control, modifier = Modifier.fillMaxWidth().testTag("upd-progress"))
            } else {
                LinearProgressIndicator(color = colors.accent, trackColor = colors.control, modifier = Modifier.fillMaxWidth().testTag("upd-progress"))
            }
        }
        if (status != null) {
            Text(status, style = Orrery.type.body.copy(color = if (failed) colors.error else colors.inkMuted), modifier = Modifier.testTag("upd-status"))
        }
        when (state.phase) {
            ApkPhase.Idle, ApkPhase.Failed -> OrreryButton(
                label = stringResource(if (failed) R.string.apk_retry else R.string.upd_install),
                onClick = actions.onStart,
                icon = Icons.Rounded.Download,
                modifier = Modifier.testTag("upd-install"),
            )
            ApkPhase.NeedPermission -> {
                OrreryButton(stringResource(R.string.apk_open_settings), actions.onSettings, Modifier.testTag("upd-settings"))
                OrreryButton(stringResource(R.string.apk_retry), actions.onStart, Modifier.testTag("upd-retry"), kind = ButtonKind.Ghost)
            }
            ApkPhase.Downloading -> OrreryButton(stringResource(R.string.apk_cancel), actions.onCancel, Modifier.testTag("upd-cancel"), kind = ButtonKind.Ghost)
            else -> Unit
        }
    }
}

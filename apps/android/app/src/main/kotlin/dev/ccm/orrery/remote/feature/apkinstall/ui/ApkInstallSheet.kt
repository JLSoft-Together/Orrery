package dev.ccm.orrery.remote.feature.apkinstall.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Cloud
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.Icon
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkError
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkInstallState
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkOffer
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkRoute
import java.util.Locale

@Immutable
data class ApkSheetUi(val offer: ApkOffer, val state: ApkInstallState, val route: ApkRoute?)

@Immutable
class ApkSheetActions(val onStart: () -> Unit, val onCancel: () -> Unit, val onSettings: () -> Unit, val onClose: () -> Unit)

fun apkErrorText(error: ApkError): Int = when (error) {
    ApkError.Expired -> R.string.apk_err_expired
    ApkError.Lan -> R.string.apk_err_lan
    ApkError.Relay -> R.string.apk_err_relay
    ApkError.Interrupted -> R.string.apk_err_interrupted
    ApkError.Space -> R.string.apk_err_space
    ApkError.Size -> R.string.apk_err_size
    ApkError.Sha -> R.string.apk_err_sha
    ApkError.Permission -> R.string.apk_need_permission
    ApkError.InstallFailed -> R.string.apk_err_install
    ApkError.Invalid -> R.string.apk_err_invalid
}

fun apkSizeText(bytes: Long): String = String.format(Locale.US, "%.1f MB", bytes / 1_048_576.0)

@Composable
private fun statusText(s: ApkInstallState): String = when (s.phase) {
    ApkPhase.Idle -> stringResource(R.string.apk_ready)
    ApkPhase.Downloading -> s.fraction?.let { stringResource(R.string.apk_downloading_percent, (it * 100).toInt()) } ?: stringResource(R.string.apk_downloading)
    ApkPhase.Verifying -> stringResource(R.string.apk_verifying)
    ApkPhase.Installing -> stringResource(R.string.apk_installing)
    ApkPhase.Started -> stringResource(R.string.apk_started)
    ApkPhase.NeedPermission -> stringResource(R.string.apk_need_permission)
    ApkPhase.Failed -> stringResource(apkErrorText(s.error ?: ApkError.Interrupted))
}

@Composable
fun ApkInstallSheet(ui: ApkSheetUi, actions: ApkSheetActions, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val offer = ui.offer
    val s = ui.state
    val failed = s.phase == ApkPhase.Failed
    val name = listOf(offer.app, offer.variant).filter { it.isNotEmpty() }.joinToString(", ")
    Column(
        modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 4.dp, bottom = 20.dp).testTag("apk-sheet"),
        verticalArrangement = Arrangement.spacedBy(Orrery.spacing.xs),
    ) {
        Text(stringResource(R.string.apk_title), style = Orrery.type.title)
        Text(listOf(name, apkSizeText(offer.size)).filter { it.isNotEmpty() }.joinToString(", "), style = Orrery.type.body.copy(color = colors.inkMuted))
        if (offer.version.isNotEmpty()) {
            Text(stringResource(R.string.apk_version_line, offer.version), maxLines = 1, overflow = TextOverflow.Ellipsis, style = Orrery.type.body.copy(color = colors.inkMuted), modifier = Modifier.testTag("apk-version"))
        }
        if (offer.notes.isNotEmpty()) {
            Text(offer.notes, maxLines = 3, overflow = TextOverflow.Ellipsis, style = Orrery.type.body, modifier = Modifier.testTag("apk-notes"))
        }
        Column(Modifier.padding(top = Orrery.spacing.lg), verticalArrangement = Arrangement.spacedBy(Orrery.spacing.sm)) {
            val route = ui.route
            if (route != null && (s.busy || failed)) {
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.testTag("apk-route")) {
                    Icon(if (route == ApkRoute.Relay) Icons.Outlined.Cloud else Icons.Rounded.Wifi, null, tint = colors.inkMuted, modifier = Modifier.size(16.dp))
                    Text(
                        stringResource(if (route == ApkRoute.Relay) R.string.apk_via_relay else R.string.apk_via_wifi),
                        style = Orrery.type.caption,
                        modifier = Modifier.padding(start = 6.dp),
                    )
                }
            }
            if (s.busy) {
                val f = s.fraction
                if (s.phase == ApkPhase.Downloading && f != null) {
                    LinearProgressIndicator(progress = { f }, color = colors.accent, trackColor = colors.control, modifier = Modifier.fillMaxWidth().testTag("apk-progress"))
                } else {
                    LinearProgressIndicator(color = colors.accent, trackColor = colors.control, modifier = Modifier.fillMaxWidth().testTag("apk-progress"))
                }
            }
            Text(
                statusText(s),
                style = Orrery.type.body.copy(color = if (failed) colors.error else colors.ink),
                modifier = Modifier.testTag("apk-status"),
            )
        }
        Column(Modifier.padding(top = Orrery.spacing.lg), verticalArrangement = Arrangement.spacedBy(Orrery.spacing.sm)) {
            when (s.phase) {
                ApkPhase.Idle, ApkPhase.Failed ->
                    OrreryButton(stringResource(if (failed) R.string.apk_retry else R.string.apk_start), actions.onStart, Modifier.testTag("apk-start"))
                ApkPhase.NeedPermission -> {
                    OrreryButton(stringResource(R.string.apk_open_settings), actions.onSettings, Modifier.testTag("apk-settings"))
                    OrreryButton(stringResource(R.string.apk_retry), actions.onStart, Modifier.testTag("apk-retry"), kind = ButtonKind.Ghost)
                }
                ApkPhase.Downloading ->
                    OrreryButton(stringResource(R.string.apk_cancel), actions.onCancel, Modifier.testTag("apk-cancel"), kind = ButtonKind.Ghost)
                ApkPhase.Started ->
                    OrreryButton(stringResource(R.string.apk_close), actions.onClose, Modifier.testTag("apk-close"), kind = ButtonKind.Ghost)
                else -> Unit
            }
        }
    }
}

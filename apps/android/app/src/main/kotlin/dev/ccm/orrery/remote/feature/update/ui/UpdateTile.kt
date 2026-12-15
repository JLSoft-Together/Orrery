package dev.ccm.orrery.remote.feature.update.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.update.domain.ReleaseInfo
import dev.ccm.orrery.remote.feature.update.engine.UpdatePhase
import dev.ccm.orrery.remote.feature.update.engine.UpdateState

@Composable
fun UpdateTile(
    state: UpdateState,
    onCheck: () -> Unit,
    modifier: Modifier = Modifier,
    panel: @Composable (ReleaseInfo) -> Unit,
) {
    val colors = Orrery.colors
    val release = state.release
    val status = when (state.phase) {
        UpdatePhase.Checking -> stringResource(R.string.upd_checking)
        UpdatePhase.UpToDate -> stringResource(R.string.upd_up_to_date)
        UpdatePhase.Offline -> stringResource(R.string.upd_offline)
        UpdatePhase.Failed -> stringResource(R.string.upd_failed)
        else -> null
    }
    OrreryCard(modifier.fillMaxWidth().testTag("upd-tile")) {
        Column(Modifier.fillMaxWidth()) {
            if (state.current.isNotEmpty()) {
                Text(stringResource(R.string.upd_version, state.current), style = Orrery.type.titleSmall, modifier = Modifier.testTag("upd-current"))
            }
            if (status != null) {
                val bad = state.phase == UpdatePhase.Failed || state.phase == UpdatePhase.Offline
                Text(
                    status,
                    style = Orrery.type.caption.copy(color = if (bad) colors.error else colors.inkMuted),
                    modifier = Modifier.padding(top = 4.dp).testTag("upd-note"),
                )
            }
            if (state.phase == UpdatePhase.Available && release != null) {
                Spacer(Modifier.height(12.dp))
                Text(stringResource(R.string.upd_available, release.version), style = Orrery.type.title, modifier = Modifier.testTag("upd-available"))
                if (release.notes.isNotEmpty()) {
                    Text(release.notes, style = Orrery.type.caption, modifier = Modifier.padding(top = 6.dp, bottom = 4.dp).testTag("upd-notes"))
                }
                Spacer(Modifier.height(8.dp))
                when {
                    release.apk == null -> Text(stringResource(R.string.upd_no_apk), style = Orrery.type.body.copy(color = colors.inkMuted), modifier = Modifier.testTag("upd-no-apk"))
                    !release.apk.installable -> Text(stringResource(R.string.upd_no_digest), style = Orrery.type.body.copy(color = colors.inkMuted), modifier = Modifier.testTag("upd-no-digest"))
                    else -> panel(release)
                }
            }
            Spacer(Modifier.height(12.dp))
            OrreryButton(
                label = stringResource(R.string.upd_check),
                onClick = if (state.checking) null else onCheck,
                icon = Icons.Rounded.Refresh,
                kind = ButtonKind.Secondary,
                loading = state.checking,
                modifier = Modifier.testTag("upd-check"),
            )
        }
    }
}

@Composable
fun UpdateBanner(version: String, onOpen: () -> Unit, onDismiss: () -> Unit, modifier: Modifier = Modifier) {
    OrreryCard(modifier.fillMaxWidth().testTag("upd-banner"), onClick = onOpen, padding = androidx.compose.foundation.layout.PaddingValues(start = 14.dp, top = 4.dp, end = 4.dp, bottom = 4.dp)) {
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.Start) {
            Icon(Icons.Rounded.SystemUpdate, contentDescription = null, tint = Orrery.colors.accentInk)
            Spacer(Modifier.width(12.dp))
            Text(
                stringResource(R.string.upd_available, version),
                style = Orrery.type.titleSmall,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.weight(1f),
            )
            OrreryIconButton(Icons.Rounded.Close, stringResource(R.string.upd_dismiss), onClick = onDismiss, modifier = Modifier.testTag("upd-banner-close"))
        }
    }
}

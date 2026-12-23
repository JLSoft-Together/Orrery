package dev.ccm.orrery.remote.feature.pairing.ui

import android.Manifest
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.NotificationsActive
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pairing.domain.NotifyAsk

private enum class NotifyGate { Checking, Asking, Done }

@Composable
fun PairedNotifyGate(machineId: String, notifyAsk: NotifyAsk, onPaired: (String) -> Unit) {
    val done by rememberUpdatedState(onPaired)
    var gate by remember(machineId) { mutableStateOf(NotifyGate.Checking) }
    val finish = {
        notifyAsk.markAsked()
        gate = NotifyGate.Done
    }
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { finish() }
    LaunchedEffect(machineId) {
        gate = if (notifyAsk.needed()) NotifyGate.Asking else NotifyGate.Done
    }
    LaunchedEffect(gate) {
        if (gate == NotifyGate.Done) done(machineId)
    }
    if (gate != NotifyGate.Asking) return
    OrreryBottomSheet(onDismiss = finish) {
        PairedNotifyContent(
            onAllow = {
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) launcher.launch(Manifest.permission.POST_NOTIFICATIONS) else finish()
            },
            onLater = finish,
        )
    }
}

@Composable
fun PairedNotifyContent(onAllow: () -> Unit, onLater: () -> Unit) {
    val space = Orrery.spacing
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = space.xl, vertical = space.sm).testTag("pair-notify"),
        verticalArrangement = Arrangement.spacedBy(space.md),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(space.md)) {
            Icon(Icons.Rounded.CheckCircle, contentDescription = null, tint = Orrery.colors.done, modifier = Modifier.size(24.dp))
            Text(stringResource(R.string.pair_notify_title), style = Orrery.type.title, color = Orrery.colors.ink)
        }
        Text(stringResource(R.string.pair_notify_body), style = Orrery.type.body, color = Orrery.colors.ink)
        Row(horizontalArrangement = Arrangement.spacedBy(space.md)) {
            OrreryButton(
                label = stringResource(R.string.pair_notify_later),
                onClick = onLater,
                kind = ButtonKind.Secondary,
                modifier = Modifier.weight(1f).testTag("pair-notify-later"),
            )
            OrreryButton(
                label = stringResource(R.string.pair_notify_allow),
                onClick = onAllow,
                icon = Icons.Rounded.NotificationsActive,
                modifier = Modifier.weight(1f).testTag("pair-notify-allow"),
            )
        }
    }
}

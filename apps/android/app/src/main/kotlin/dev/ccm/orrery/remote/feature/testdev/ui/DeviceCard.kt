package dev.ccm.orrery.remote.feature.testdev.ui

import android.graphics.BitmapFactory
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.Subject
import androidx.compose.material.icons.outlined.CleaningServices
import androidx.compose.material.icons.outlined.DevicesOther
import androidx.compose.material.icons.outlined.PhotoCamera
import androidx.compose.material.icons.outlined.PhoneAndroid
import androidx.compose.material.icons.rounded.CheckCircle
import androidx.compose.material.icons.rounded.ErrorOutline
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.RestartAlt
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.ShimmerHost
import dev.ccm.orrery.remote.core.kit.SkeletonBlock
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.testdev.domain.TestAction
import dev.ccm.orrery.remote.feature.testdev.domain.TestApp
import dev.ccm.orrery.remote.feature.testdev.domain.TestShot
import dev.ccm.orrery.remote.feature.testdev.domain.TestDevice
import dev.ccm.orrery.remote.feature.testdev.domain.actionEnabled
import dev.ccm.orrery.remote.feature.testdev.domain.shotClock

private fun iconOf(action: TestAction): ImageVector = when (action) {
    TestAction.Install -> Icons.Rounded.SystemUpdate
    TestAction.Launch -> Icons.Rounded.PlayArrow
    TestAction.Shot -> Icons.Outlined.PhotoCamera
    TestAction.Clear -> Icons.Outlined.CleaningServices
    TestAction.Reinstall -> Icons.Rounded.RestartAlt
}

@Composable
private fun labelOf(action: TestAction): String = stringResource(
    when (action) {
        TestAction.Install -> R.string.qd_install
        TestAction.Launch -> R.string.qd_launch
        TestAction.Shot -> R.string.qd_shot
        TestAction.Clear -> R.string.qd_clear
        TestAction.Reinstall -> R.string.qd_reinstall
    },
)

fun decodeShot(shot: TestShot): androidx.compose.ui.graphics.ImageBitmap? =
    BitmapFactory.decodeByteArray(shot.bytes, 0, shot.bytes.size)?.asImageBitmap()

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun DeviceCard(
    device: TestDevice,
    app: TestApp?,
    full: Boolean,
    busy: Boolean,
    shot: TestShot?,
    onAction: (TestAction) -> Unit,
    onShot: () -> Unit,
    onLog: (() -> Unit)?,
    modifier: Modifier = Modifier,
) {
    val colors = Orrery.colors
    val tone = if (device.ready) colors.done else colors.waiting
    OrreryCard(modifier.fillMaxWidth().testTag("qd-device-${device.id}")) {
        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(if (device.emulator) Icons.Outlined.DevicesOther else Icons.Outlined.PhoneAndroid, contentDescription = null, modifier = Modifier.size(20.dp))
                Text(
                    text = if (device.emulator) "${device.name}, ${stringResource(R.string.qd_emulator)}" else device.name,
                    style = Orrery.type.title,
                    maxLines = 1,
                    modifier = Modifier.weight(1f).padding(horizontal = 8.dp),
                )
                Icon(if (device.ready) Icons.Rounded.CheckCircle else Icons.Rounded.ErrorOutline, contentDescription = null, tint = tone, modifier = Modifier.size(16.dp))
                Text(
                    text = stringResource(if (device.ready) R.string.qd_online else R.string.qd_not_ready),
                    style = Orrery.type.caption.copy(color = tone, fontWeight = FontWeight.Bold),
                    modifier = Modifier.padding(start = 4.dp),
                )
            }
            ShotPreview(device, shot, onShot)
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                for (action in TestAction.entries) {
                    val enabled = actionEnabled(action, full, device, app, busy)
                    OrreryButton(
                        label = labelOf(action),
                        onClick = if (enabled) ({ onAction(action) }) else null,
                        icon = iconOf(action),
                        kind = if (action.dangerous) ButtonKind.Danger else ButtonKind.Secondary,
                        expand = false,
                        modifier = Modifier.testTag("qd-${action.wire}-${device.id}"),
                    )
                }
                if (onLog != null) {
                    OrreryButton(
                        label = stringResource(R.string.qd_log),
                        onClick = onLog,
                        icon = Icons.AutoMirrored.Rounded.Subject,
                        kind = ButtonKind.Secondary,
                        expand = false,
                        modifier = Modifier.testTag("qd-log-${device.id}"),
                    )
                }
            }
            if (busy) {
                ShimmerHost(Modifier.fillMaxWidth().testTag("qd-busy-${device.id}")) { SkeletonBlock(Modifier.fillMaxWidth(), height = 3.dp, radius = 1.5.dp) }
            }
        }
    }
}

@Composable
private fun ShotPreview(device: TestDevice, shot: TestShot?, onShot: () -> Unit) {
    val shape = RoundedCornerShape(10.dp)
    if (shot == null) {
        Box(Modifier.fillMaxWidth().heightIn(min = 72.dp).clip(shape).background(Orrery.colors.raised), contentAlignment = Alignment.Center) {
            Text(stringResource(R.string.qd_no_shot), style = Orrery.type.body.copy(color = Orrery.colors.inkMuted))
        }
        return
    }
    val bitmap = remember(shot) { decodeShot(shot) }
    val description = stringResource(R.string.qd_shot_label, device.name)
    Column(
        Modifier.fillMaxWidth().clip(shape).clickable(role = Role.Button, onClickLabel = description, onClick = onShot).testTag("qd-preview-${device.id}"),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        if (bitmap != null) {
            Image(bitmap, contentDescription = description, contentScale = ContentScale.Fit, modifier = Modifier.heightIn(max = 320.dp).clip(shape))
        }
        Text(
            stringResource(R.string.qd_shot_at, shotClock(shot.atMillis)),
            style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
            modifier = Modifier.padding(top = 4.dp),
        )
    }
}

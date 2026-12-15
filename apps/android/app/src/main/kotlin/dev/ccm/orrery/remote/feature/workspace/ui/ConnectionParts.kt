package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.PhonelinkErase
import androidx.compose.material.icons.rounded.SystemUpdate
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.ConnectionBanner
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.kit.showsBanner
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.workspace.domain.ElapsedUnit
import dev.ccm.orrery.remote.feature.workspace.domain.shortElapsed
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

@Composable
fun elapsedLabel(millis: Long): String {
    val elapsed = shortElapsed(millis)
    return when (elapsed.unit) {
        ElapsedUnit.LessThanMinute -> stringResource(R.string.duration_less_than_minute)
        ElapsedUnit.Minutes -> stringResource(R.string.duration_minutes, elapsed.value)
        ElapsedUnit.Hours -> stringResource(R.string.duration_hours, elapsed.value)
        ElapsedUnit.Days -> stringResource(R.string.duration_days, elapsed.value)
    }
}

private val ClockFormat: DateTimeFormatter = DateTimeFormatter.ofPattern("HH:mm", Locale.ROOT)

fun clockOf(epochMillis: Long, zone: ZoneId = ZoneId.systemDefault()): String =
    ClockFormat.withZone(zone).format(Instant.ofEpochMilli(epochMillis))

@Composable
fun OfflineNotice(
    link: LinkState?,
    updatedAt: Long?,
    nowMillis: () -> Long,
    onRetryNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val visible = link != null && link.showsBanner()
    val now by rememberNowMillis(visible, nowMillis)
    if (link == null) return
    Column(modifier.padding(horizontal = 16.dp).testTag("offline-notice")) {
        ConnectionBanner(link = link, nowMillis = now, onRetryNow = onRetryNow)
        if (visible) {
            val title = if (updatedAt == null) stringResource(R.string.offline_no_data) else stringResource(R.string.offline_banner, clockOf(updatedAt))
            Text(text = title, style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted), modifier = Modifier.padding(bottom = 4.dp))
            if (updatedAt != null) {
                Text(
                    text = stringResource(R.string.offline_data_age, elapsedLabel(now - updatedAt)),
                    style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                    modifier = Modifier.padding(bottom = 8.dp),
                )
            }
        }
    }
}

@Composable
fun GateScreen(
    status: LinkStatus,
    onBack: () -> Unit,
    onRemove: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val revoked = status == LinkStatus.Revoked
    Column(modifier.fillMaxSize().testTag(if (revoked) "gate-revoked" else "gate-proto")) {
        OrreryTopBar(title = "", onBack = onBack, backDescription = stringResource(R.string.back))
        EmptyState(
            title = stringResource(if (revoked) R.string.revoked_title else R.string.proto_title),
            body = stringResource(if (revoked) R.string.revoked_body else R.string.proto_body),
            art = {
                Icon(
                    if (revoked) Icons.Rounded.PhonelinkErase else Icons.Rounded.SystemUpdate,
                    contentDescription = null,
                    modifier = Modifier.size(64.dp),
                    tint = Orrery.colors.error,
                )
            },
        ) {
            OrreryButton(
                label = stringResource(if (revoked) R.string.remove_machine else R.string.back),
                onClick = if (revoked) onRemove else onBack,
                kind = if (revoked) ButtonKind.Danger else ButtonKind.Primary,
                expand = false,
                modifier = Modifier.testTag("gate-action"),
            )
        }
    }
}

package dev.ccm.orrery.remote.feature.home.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Dashboard
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.FrontHand
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.CloudOff
import androidx.compose.material.icons.rounded.Computer
import androidx.compose.material.icons.rounded.QrCodeScanner
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import kotlinx.coroutines.delay
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.LinkPill
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryCard
import dev.ccm.orrery.remote.core.kit.OrreryIconTile
import dev.ccm.orrery.remote.core.kit.quietSize
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.home.domain.DuplicateModel
import dev.ccm.orrery.remote.feature.home.domain.HomePhase

@Composable
fun AllWaitingStrip(count: Int, onClick: () -> Unit, modifier: Modifier = Modifier) {
    Column(modifier.fillMaxWidth().quietSize()) {
        if (count > 0) {
            OrreryCard(modifier = Modifier.padding(top = Orrery.spacing.sm, bottom = Orrery.spacing.xs).testTag("all-waiting-strip"), onClick = onClick) {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(Icons.Outlined.FrontHand, contentDescription = null, tint = Orrery.colors.waiting)
                    Spacer(Modifier.width(Orrery.spacing.md))
                    Text(stringResource(R.string.all_waiting_strip, count), style = Orrery.type.titleSmall, modifier = Modifier.weight(1f))
                    Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = Orrery.colors.inkFaint)
                }
            }
        }
    }
}

@Composable
fun StatesTile(onClick: () -> Unit) {
    ListRow(
        title = stringResource(R.string.ms_title),
        leading = { Icon(Icons.Outlined.Dashboard, contentDescription = null, tint = Orrery.colors.inkMuted) },
        trailing = { Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = Orrery.colors.inkMuted) },
        onClick = onClick,
        modifier = Modifier.testTag("home-states"),
    )
}

@Composable
fun DuplicatesCard(items: List<DuplicateModel>, onClean: () -> Unit) {
    OrreryCard(modifier = Modifier.fillMaxWidth().testTag("home-duplicates")) {
        Column {
            for (item in items) {
                Row(Modifier.padding(vertical = Orrery.spacing.sm), verticalAlignment = Alignment.CenterVertically) {
                    OrreryIconTile(Icons.Rounded.Computer, active = false)
                    Spacer(Modifier.width(Orrery.spacing.md))
                    Column(Modifier.weight(1f)) {
                        Text(item.title, style = Orrery.type.titleSmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(stringResource(R.string.paired_on, item.pairedOn), style = Orrery.type.caption)
                    }
                    Spacer(Modifier.width(Orrery.spacing.sm))
                    LinkPill(item.link)
                }
            }
            OrreryButton(
                label = quantityResource(R.plurals.clean_old, items.size),
                onClick = onClean,
                kind = ButtonKind.Ghost,
                icon = Icons.Outlined.DeleteOutline,
                modifier = Modifier.testTag("clean-old"),
            )
        }
    }
}

@Composable
fun EmptyMachines(onPair: () -> Unit, onPaste: (() -> Unit)? = null) {
    EmptyState(
        title = stringResource(R.string.no_machines),
        body = stringResource(R.string.no_machines_hint),
        actions = {
            OrreryButton(
                label = stringResource(R.string.pair_scan_button),
                onClick = onPair,
                icon = Icons.Rounded.QrCodeScanner,
                expand = false,
                modifier = Modifier.testTag("pair-empty"),
            )
            if (onPaste != null) {
                OrreryButton(
                    label = stringResource(R.string.pair_paste_open),
                    onClick = onPaste,
                    kind = ButtonKind.Ghost,
                    expand = false,
                    modifier = Modifier.testTag("pair-empty-paste"),
                )
            }
        },
    )
}

const val RETRY_COOLDOWN_MILLIS = 3_000L

fun HomePhase.sectionRes(): Int = when (this) {
    HomePhase.Connected -> R.string.home_section_connected
    HomePhase.Connecting -> R.string.home_section_connecting
    HomePhase.Offline -> R.string.home_section_offline
}

@Composable
fun OfflineNotice(onRetry: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true) {
    var cooling by remember { mutableStateOf(false) }
    LaunchedEffect(cooling) {
        if (cooling) {
            delay(RETRY_COOLDOWN_MILLIS)
            cooling = false
        }
    }
    NoticeCard(
        tone = NoticeTone.Warning,
        title = stringResource(if (enabled) R.string.home_offline_title else R.string.home_connecting_title),
        body = if (enabled) stringResource(R.string.home_offline_body) else null,
        icon = Icons.Rounded.CloudOff,
        modifier = modifier.testTag("home-offline"),
        trailing = {
            OrreryButton(
                label = stringResource(R.string.home_offline_retry),
                onClick = if (enabled && !cooling) ({ cooling = true; onRetry() }) else null,
                kind = ButtonKind.Ghost,
                expand = false,
                modifier = Modifier.testTag("home-offline-retry"),
            )
        },
    )
}

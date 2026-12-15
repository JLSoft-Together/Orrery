package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Language
import androidx.compose.material.icons.rounded.Usb
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.NoticeCard
import dev.ccm.orrery.remote.core.kit.NoticeTone
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.pairing.domain.PairAddress
import dev.ccm.orrery.remote.feature.pairing.domain.PairConfirmInfo
import dev.ccm.orrery.remote.feature.pairing.domain.PairSourceKind

@Composable
private fun InfoLine(icon: ImageVector, text: String, tag: String) {
    val muted = Orrery.colors.inkMuted
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(Orrery.spacing.xs)) {
        Icon(icon, contentDescription = null, tint = muted, modifier = Modifier.size(Orrery.spacing.lg))
        Text(text, style = Orrery.type.body, color = muted, modifier = Modifier.testTag(tag))
    }
}

@Composable
fun PairConfirmContent(
    info: PairConfirmInfo,
    state: PairUiState,
    onPair: () -> Unit,
    onCancel: () -> Unit,
) {
    val space = Orrery.spacing
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = space.xl, vertical = space.sm).testTag("pair-confirm"),
        verticalArrangement = Arrangement.spacedBy(space.md),
    ) {
        Text(
            stringResource(R.string.pair_confirm_title, info.machineName),
            style = Orrery.type.title,
            color = Orrery.colors.ink,
            modifier = Modifier.testTag("pair-confirm-title"),
        )
        val source = when (info.source) {
            PairSourceKind.Usb -> R.string.pair_confirm_source_usb
            PairSourceKind.Device -> R.string.pair_confirm_source_device
            PairSourceKind.Web -> R.string.pair_confirm_source_web
        }
        InfoLine(if (info.source == PairSourceKind.Web) Icons.Rounded.Language else Icons.Rounded.Usb, stringResource(source), "pair-confirm-source")
        when (val address = info.address) {
            is PairAddress.Ip -> InfoLine(Icons.Rounded.Wifi, stringResource(R.string.pair_confirm_address, address.ip), "pair-confirm-ip")
            PairAddress.Usb -> InfoLine(Icons.Rounded.Usb, stringResource(R.string.pair_confirm_address_usb), "pair-confirm-ip")
            PairAddress.None -> Unit
        }
        if (info.blocked) {
            NoticeCard(NoticeTone.Error, stringResource(R.string.pair_wrong_network), Modifier.testTag("pair-confirm-blocked"))
        }
        state.failure?.let {
            NoticeCard(NoticeTone.Error, stringResource(pairFailureText(it)), Modifier.testTag("pair-confirm-error"))
        }
        if (state.pairing) PairRouteRow(state.route)
        Row(horizontalArrangement = Arrangement.spacedBy(space.md)) {
            OrreryButton(
                label = stringResource(R.string.cancel),
                onClick = if (state.pairing) null else onCancel,
                kind = ButtonKind.Secondary,
                modifier = Modifier.weight(1f).testTag("pair-confirm-cancel"),
            )
            if (!info.blocked) {
                OrreryButton(
                    label = stringResource(R.string.pair_confirm_action),
                    onClick = if (state.pairing) null else onPair,
                    loading = state.pairing,
                    modifier = Modifier.weight(1f).testTag("pair-confirm-pair"),
                )
            }
        }
    }
}

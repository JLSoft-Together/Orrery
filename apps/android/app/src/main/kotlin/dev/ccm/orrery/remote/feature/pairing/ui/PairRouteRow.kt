package dev.ccm.orrery.remote.feature.pairing.ui

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Cloud
import androidx.compose.material.icons.rounded.HourglassEmpty
import androidx.compose.material.icons.rounded.Wifi
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.foundation.layout.size
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.pairing.PairFailure

@StringRes
fun pairFailureText(failure: PairFailure): Int = when (failure) {
    PairFailure.BadQr -> R.string.pair_bad_qr
    PairFailure.Expired -> R.string.pair_expired
    PairFailure.NoRoute -> R.string.pair_no_route
    PairFailure.Network -> R.string.pair_network
    PairFailure.KeyMismatch -> R.string.pair_key_mismatch
    PairFailure.Timeout -> R.string.pair_timeout
    PairFailure.Denied -> R.string.pair_denied
    PairFailure.Protocol -> R.string.pair_protocol
}

@Composable
fun PairRouteRow(route: LinkRoute?, modifier: Modifier = Modifier) {
    val (icon, text) = when (route) {
        LinkRoute.Lan -> Icons.Rounded.Wifi to R.string.pair_via_lan
        LinkRoute.Relay -> Icons.Outlined.Cloud to R.string.pair_via_relay
        null -> Icons.Rounded.HourglassEmpty to R.string.pairing
    }
    val muted = Orrery.colors.inkMuted
    Row(
        modifier = modifier.fillMaxWidth().testTag("pair-route-${route?.name?.lowercase() ?: "none"}"),
        horizontalArrangement = Arrangement.spacedBy(Orrery.spacing.xs, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(icon, contentDescription = null, tint = muted, modifier = Modifier.size(Orrery.spacing.lg))
        Text(stringResource(text), style = Orrery.type.body, color = muted)
    }
}

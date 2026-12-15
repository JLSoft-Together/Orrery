package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ConnectionBanner
import dev.ccm.orrery.remote.core.kit.rememberNowMillis
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.link.LinkState
import kotlinx.coroutines.delay

const val REJOINED_MILLIS = 1_600L

@Composable
fun ReconnectStrip(
    machineId: String,
    link: LinkState,
    nowMillis: () -> Long,
    onRetryNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val tracker = remember { CalmTracker() }
    val now by rememberNowMillis(!link.isReady, nowMillis)
    val shown = tracker.view(machineId, link, if (link.isReady) nowMillis() else now).link
    var rejoined by remember { mutableStateOf(false) }
    var wasDown by remember { mutableStateOf(false) }
    LaunchedEffect(link.isReady) {
        if (!link.isReady) {
            wasDown = true
            rejoined = false
        } else if (wasDown) {
            wasDown = false
            rejoined = true
            delay(REJOINED_MILLIS)
            rejoined = false
        }
    }
    Column(modifier.fillMaxWidth().padding(horizontal = 12.dp)) {
        if (shown != null) ConnectionBanner(shown, now, onRetryNow, Modifier.testTag("chat-reconnect"))
        if (rejoined && link.isReady) RejoinedLine()
    }
}

@Composable
private fun RejoinedLine() {
    Row(
        Modifier.fillMaxWidth().height(28.dp).testTag("chat-rejoined"),
        horizontalArrangement = Arrangement.Center,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Icon(Icons.Rounded.Check, contentDescription = null, modifier = Modifier.size(14.dp), tint = Orrery.colors.done)
        Spacer(Modifier.width(8.dp))
        Text(text = stringResource(R.string.chat_rejoined), style = Orrery.type.caption.copy(color = Orrery.colors.done))
    }
}

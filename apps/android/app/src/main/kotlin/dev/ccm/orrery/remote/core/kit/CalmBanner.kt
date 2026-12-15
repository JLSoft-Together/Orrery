package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.link.LinkState

@Composable
fun rememberCalmLink(key: String, link: LinkState, nowMillis: () -> Long): LinkState? {
    val tracker = remember { CalmTracker() }
    val now: State<Long> = rememberNowMillis(!link.isReady, nowMillis)
    return tracker.view(key, link, if (link.isReady) nowMillis() else now.value).link
}

@Composable
fun CalmConnectionBanner(
    key: String,
    link: LinkState,
    nowMillis: () -> Long,
    onRetryNow: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val shown = rememberCalmLink(key, link, nowMillis)
    val now by rememberNowMillis(!link.isReady, nowMillis)
    if (shown != null) ConnectionBanner(shown, now, onRetryNow, modifier)
}

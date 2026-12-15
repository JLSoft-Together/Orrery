package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Sync
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.core.theme.OrreryTheme
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus

val ReconnectingLink = LinkState(
    status = LinkStatus.Reconnecting,
    reason = LinkReason.DesktopAbsent,
    attempt = 3,
    retryInMillis = 12_000,
    retrySetAtMillis = 1_000,
)

val ReadyLink = LinkState(status = LinkStatus.Ready, route = LinkRoute.Lan)

@Composable
fun GalleryFrame(dark: Boolean, content: @Composable () -> Unit) {
    OrreryTheme(darkTheme = dark) {
        Column(
            modifier = Modifier.width(360.dp).background(Orrery.colors.canvas).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) { content() }
    }
}

@Composable
fun ButtonsSection() {
    OrreryButton(label = "Primary", onClick = {}, icon = Icons.Rounded.Add)
    OrreryButton(label = "Secondary", onClick = {}, kind = ButtonKind.Secondary)
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OrreryButton(label = "Text", onClick = {}, kind = ButtonKind.Ghost, expand = false)
        OrreryButton(label = "Danger", onClick = {}, kind = ButtonKind.Danger, expand = false)
        OrreryButton(label = "Off", onClick = null, expand = false)
    }
}

@Composable
fun ChipsSection() {
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        RailChip(RailState.Working)
        RailChip(RailState.Asked)
        RailChip(RailState.Done)
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        RailChip(RailState.Failed, dense = true)
        RailChip(RailState.Idle, dense = true)
        OrreryChip(tone = ChipTone.Info, label = "Relay", icon = Icons.Rounded.Sync)
    }
    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        OrreryFilterChip(label = "All", selected = true, onClick = {})
        OrreryFilterChip(label = "Claude", selected = false, onClick = {})
        AgentTile("claude")
        AgentTile("codex")
        AgentTile(null)
    }
    OrrerySegmented(labels = listOf("Live", "Chat", "Files"), index = 1, onChange = {})
}

@Composable
fun CardsSection() {
    SectionLabel("Machines", count = 2)
    OrreryCard(modifier = Modifier.fillMaxWidth(), onClick = {}, barColor = Orrery.colors.working) {
        Text("Mac Studio", style = Orrery.type.titleSmall)
    }
    OrreryCard(modifier = Modifier.fillMaxWidth(), muted = true) {
        Text("Muted card", style = Orrery.type.body)
    }
    NoticeCard(tone = NoticeTone.Warning, title = "Heads up", body = "Notice body text")
    NoticeCard(tone = NoticeTone.Error, title = "Failed", body = "Something broke")
}

@Composable
fun BannerSection() {
    ConnectionBanner(link = ReconnectingLink, nowMillis = 4_000, onRetryNow = {})
    LinkPill(link = ReadyLink, latencyMs = 18)
    LinkPill(link = ReconnectingLink)
    LinkChip(link = ReadyLink)
    OrreryDialogContent(title = "Forget computer?", body = "The phone will forget this computer.") {
        OrreryButton(label = "Cancel", onClick = {}, kind = ButtonKind.Ghost, expand = false)
        OrreryButton(label = "Forget", onClick = {}, kind = ButtonKind.Danger, expand = false)
    }
}

@Composable
fun StatesSection() {
    Box(Modifier.height(230.dp).fillMaxWidth()) {
        EmptyState(title = "No computers yet", body = "Open Settings, Remote on the computer and scan the QR code.") {
            OrreryButton(label = "Pair", onClick = {}, expand = false)
        }
    }
    Box(Modifier.height(150.dp).fillMaxWidth()) { ErrorState(onRetry = {}) }
}

@Composable
fun SkeletonSection() {
    SkeletonRows(modifier = Modifier.height(260.dp), count = 3)
    SkeletonLines(modifier = Modifier.height(100.dp), count = 4)
}

@Composable
fun ListSection() {
    OrreryTopBar(title = "Machines", subtitle = "2 online", onBack = {}, backDescription = "Back")
    OrreryTextField(value = "", onValueChange = {}, placeholder = "Name")
    OrrerySearchField(value = "claude", onValueChange = {}, placeholder = "Search", clearDescription = "Clear")
    OrreryTextField(value = "x", onValueChange = {}, error = "Name is too short")
    ListRow(
        title = "Mac Studio",
        subtitle = "Connected over LAN",
        leading = { AgentTile("claude") },
        trailing = { RailChip(RailState.Working, dense = true) },
        selected = true,
        onClick = {},
    )
    ListRow(title = "MacBook Pro", subtitle = "Offline", leading = { AgentTile("codex") }, onClick = {})
    OrreryBanner(tone = NoticeTone.Info, message = "Updated just now", dismissDescription = "Dismiss", onDismiss = {})
    OrreryBanner(tone = NoticeTone.Error, title = "Failed", message = "Could not reach the relay")
    ErrorRetry(message = "Load failed", onRetry = {})
    OrreryButton(label = "Loading", onClick = {}, loading = true)
}

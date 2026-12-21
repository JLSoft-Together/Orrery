package dev.ccm.orrery.remote.feature.home.ui

import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.feature.home.domain.MachineFacts
import dev.ccm.orrery.remote.feature.home.domain.PaneTally
import dev.ccm.orrery.remote.feature.home.domain.buildHomeModel
import dev.ccm.orrery.remote.feature.home.domain.mk
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import java.time.ZoneOffset

const val NOW = 4_000L

val ReadyLan = LinkState(LinkStatus.Ready, LinkRoute.Lan)
val ReconnectingIn12 = LinkState(
    status = LinkStatus.Reconnecting,
    reason = LinkReason.DesktopAbsent,
    attempt = 3,
    retryInMillis = 12_000,
    retrySetAtMillis = 1_000,
)

fun twoMachinesState(): HomeUiState {
    val machines = listOf(
        mk("a", "Studio", 1, alias = "Desk"),
        mk("b", "Laptop", 2),
        mk("r", "Old PC", 3, revoked = true),
        mk("d", "Laptop", 2, at = 5),
    )
    val facts = mapOf(
        "a" to MachineFacts(
            link = ReadyLan,
            stale = false,
            hasWorkspace = true,
            tally = PaneTally(panes = 5, working = 2, idle = 1, needs = 2),
            inboxWaiting = 2,
        ),
        "b" to MachineFacts(link = ReconnectingIn12, stale = true, hasWorkspace = true, updatedAt = 1_797_249_600_000L, tally = PaneTally(panes = 3), inboxWaiting = 1),
    )
    return HomeUiState.Loaded(buildHomeModel(machines, facts, CalmTracker(0), NOW, ZoneOffset.UTC))
}

fun emptyState(): HomeUiState = HomeUiState.Loaded(buildHomeModel(emptyList(), emptyMap(), CalmTracker(), NOW, ZoneOffset.UTC))

class Taps {
    val calls = mutableListOf<String>()

    fun actions(debug: Boolean = false) = HomeActions(
        onOpen = { calls += "open:$it" },
        onPair = { calls += "pair" },
        onStates = { calls += "states" },
        onOpenInbox = { calls += "inbox" },
        onRetryNow = { calls += "retry:$it" },
        onReconnect = { calls += "reconnect:$it" },
        onRename = { id, name -> calls += "rename:$id:$name" },
        onForget = { calls += "forget:$it" },
        onCleanDuplicates = { calls += "clean:${it.joinToString(",")}" },
        onTerminalSpike = if (debug) ({ calls += "spike" }) else null,
    )
}

fun calmState(): HomeUiState {
    val machines = listOf(mk("a", "Studio", 1, alias = "Desk"), mk("b", "Laptop", 2))
    val facts = mapOf(
        "a" to MachineFacts(link = ReadyLan, stale = false, hasWorkspace = true, tally = PaneTally(panes = 2)),
        "b" to MachineFacts(link = ReadyLan, stale = false, hasWorkspace = true, tally = PaneTally(panes = 1)),
    )
    return HomeUiState.Loaded(buildHomeModel(machines, facts, CalmTracker(0), NOW, ZoneOffset.UTC))
}

fun offlineState(): HomeUiState {
    val machines = listOf(mk("a", "Studio", 1, alias = "Desk"), mk("b", "Laptop", 2), mk("r", "Old PC", 3, revoked = true))
    val facts = mapOf(
        "a" to MachineFacts(link = LinkState(LinkStatus.Offline, reason = LinkReason.DesktopAbsent, attempt = 2), stale = true, hasWorkspace = true, updatedAt = 1_797_249_600_000L, tally = PaneTally(panes = 3)),
        "b" to MachineFacts(link = LinkState(LinkStatus.Idle)),
    )
    return HomeUiState.Loaded(buildHomeModel(machines, facts, CalmTracker(0), NOW, ZoneOffset.UTC))
}

fun connectingState(): HomeUiState {
    val machines = listOf(mk("a", "Studio", 1), mk("b", "Laptop", 2))
    val facts = mapOf(
        "a" to MachineFacts(link = LinkState(LinkStatus.Offline)),
        "b" to MachineFacts(link = LinkState(LinkStatus.Handshaking)),
    )
    return HomeUiState.Loaded(buildHomeModel(machines, facts, CalmTracker(0), NOW, ZoneOffset.UTC))
}

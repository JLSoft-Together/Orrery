package dev.ccm.orrery.remote.feature.workspace.ui

import dev.ccm.orrery.remote.feature.home.api.SwitchRow
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.store.MachineView

const val NOW = 100_000L

fun uiOf(feed: WorkspaceFeed, grid: Boolean = false, tab: String? = null, pane: String? = null, ready: Boolean = true, timedOut: Boolean = false): WorkspaceUi =
    WorkspaceUiBuilder("m", CalmTracker(0), { "text" }).build(WorkspaceInputs(feed, grid, tab, pane, ready, timedOut, NOW))

fun readyUi(grid: Boolean = false, view: MachineView = viewOf()): WorkspaceUi = uiOf(WorkspaceFeed("Mac mini", READY, view), grid)

fun offlineUi(): WorkspaceUi = uiOf(
    WorkspaceFeed(
        "Mac mini",
        LinkState(LinkStatus.Reconnecting, reason = dev.ccm.orrery.remote.remote.link.LinkReason.DesktopAbsent, attempt = 3, retryInMillis = 9_000, retrySetAtMillis = NOW),
        viewOf(fromCache = true, stale = true, updatedAt = NOW - 14 * 60_000),
    ),
)

val SWITCH_ROWS = listOf(
    SwitchRow("m", "Mac mini", READY, 0, true),
    SwitchRow("n", "Windows PC", LinkState(), 2, false),
)

class Taps {
    val calls = mutableListOf<String>()

    fun handlers() = PaneActionHandlers(
        renameTab = { t, n -> calls += "renameTab:${t.key}:$n" },
        renameSession = { id, n -> calls += "renameSession:$id:$n" },
        move = { p, t -> calls += "move:${p.key}:$t" },
        reopen = { calls += "reopen" },
        compact = { calls += "compact:${it.key}" },
        close = { calls += "close:${it.key}" },
        stop = { calls += "stop:${it.key}" },
    )

    fun actions() = WorkspaceTabActions(
        onSelectTab = { calls += "tab:$it" },
        onSelectPane = { calls += "pane:$it" },
        onToggleGrid = { calls += "grid" },
        onAddPane = { calls += "add" },
        onRetryNow = { calls += "retryNow" },
        onRetry = { calls += "retry" },
        onRefresh = { calls += "refresh" },
        onOpen = { calls += "open:${it.key}" },
        onSwitch = { calls += "switch:$it" },
        onStates = { calls += "states" },
        onMission = { calls += "mission" },
        handlers = handlers(),
    )
}

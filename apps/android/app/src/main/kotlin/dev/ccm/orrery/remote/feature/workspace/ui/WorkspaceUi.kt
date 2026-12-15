package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.runtime.Immutable
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.workspace.domain.PaneFacts
import dev.ccm.orrery.remote.feature.workspace.domain.PaneInfo
import dev.ccm.orrery.remote.feature.workspace.domain.TabInfo
import dev.ccm.orrery.remote.feature.workspace.domain.WorkspaceModel
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import dev.ccm.orrery.remote.remote.store.ConfirmAsk

@Immutable
data class TabsContent(
    val model: WorkspaceModel,
    val tab: TabInfo,
    val paneKey: String?,
    val facts: Map<String, PaneFacts>,
) {
    val pane: PaneInfo? get() = paneKey?.let(tab::pane)
}

@Immutable
data class WorkspaceUi(
    val machineName: String = "",
    val link: LinkState = LinkState(),
    val shownLink: LinkState? = null,
    val role: DeviceRole = DeviceRole.Full,
    val chatEnabled: Boolean = false,
    val updatedAt: Long? = null,
    val grid: Boolean = false,
    val closedCount: Int = 0,
    val tabsCount: Int = 0,
    val needsCount: Int = 0,
    val inboxCount: Int = 0,
    val confirms: List<ConfirmAsk> = emptyList(),
    val deadlineMillis: Long? = null,
    val body: UiState<TabsContent> = UiState.Loading,
) {
    val online: Boolean get() = link.isReady
    val canFull: Boolean get() = role.canFull
}

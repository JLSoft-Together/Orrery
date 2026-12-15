package dev.ccm.orrery.remote.feature.workspace.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceFeed
import dev.ccm.orrery.remote.feature.workspace.domain.WorkspaceModel
import dev.ccm.orrery.remote.feature.workspace.domain.buildInboxRows
import dev.ccm.orrery.remote.feature.workspace.domain.factsFor
import dev.ccm.orrery.remote.feature.workspace.domain.resolvePane
import dev.ccm.orrery.remote.feature.workspace.domain.resolveTab
import dev.ccm.orrery.remote.feature.workspace.domain.sessionAliases
import dev.ccm.orrery.remote.remote.link.CalmTracker
import kotlinx.serialization.json.JsonObject

class WorkspaceInputs(
    val feed: WorkspaceFeed,
    val grid: Boolean,
    val tabKey: String?,
    val paneKey: String?,
    val ready: Boolean,
    val timedOut: Boolean,
    val nowMillis: Long,
)

class WorkspaceUiBuilder(private val machineId: String, private val calm: CalmTracker, private val text: (Int) -> String) {
    private var lastWorkspace: JsonObject? = null
    private var lastAliasKey: String? = null
    private var lastModel: WorkspaceModel = WorkspaceModel.Empty

    private fun modelOf(feed: WorkspaceFeed): WorkspaceModel {
        val view = feed.view
        val aliases = sessionAliases(view.snapshot)
        val key = aliases.entries.joinToString(";") { "${it.key}|${it.value}" }
        if (view.workspace === lastWorkspace && key == lastAliasKey) return lastModel
        lastWorkspace = view.workspace
        lastAliasKey = key
        lastModel = WorkspaceModel.parse(view.workspace).withAliases(aliases)
        return lastModel
    }

    fun build(input: WorkspaceInputs): WorkspaceUi {
        val feed = input.feed
        val view = feed.view
        val model = modelOf(feed)
        val calmView = calm.view(machineId, feed.link, input.nowMillis)
        val tab = resolveTab(model, input.tabKey)
        val body: UiState<TabsContent> = when {
            !input.ready -> UiState.Loading
            view.workspace == null -> if (input.timedOut && !feed.link.isReady) {
                UiState.Error(text(R.string.workspace_load_failed))
            } else {
                UiState.Loading
            }
            tab == null -> UiState.Empty(text(R.string.workspace_empty), text(R.string.workspace_empty_hint))
            else -> UiState.Content(TabsContent(model, tab, resolvePane(tab, input.paneKey)?.key, factsFor(view.snapshot, model)))
        }
        return WorkspaceUi(
            machineName = feed.machineName,
            link = feed.link,
            shownLink = calmView.link,
            role = view.role,
            chatEnabled = view.chatEnabled,
            updatedAt = view.updatedAt,
            grid = input.grid,
            closedCount = model.closedCount,
            tabsCount = model.tabs.size,
            needsCount = model.panes.count { it.needsUser },
            inboxCount = buildInboxRows(model).size,
            confirms = view.confirms,
            deadlineMillis = calmView.deadlineMillis,
            body = body,
        )
    }
}

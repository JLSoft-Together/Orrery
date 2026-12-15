package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.chat.data.ChatFeed
import dev.ccm.orrery.remote.feature.chat.domain.ChatFacts
import dev.ccm.orrery.remote.feature.chat.domain.ChatRow
import dev.ccm.orrery.remote.feature.chat.domain.ChatWorkspace
import dev.ccm.orrery.remote.feature.chat.domain.ProjectChoice
import dev.ccm.orrery.remote.feature.chat.domain.RowSummary
import dev.ccm.orrery.remote.feature.chat.domain.buildChatRows
import dev.ccm.orrery.remote.feature.chat.domain.groupChatRows
import dev.ccm.orrery.remote.feature.chat.domain.projectChoices
import dev.ccm.orrery.remote.feature.chat.domain.recentProject
import dev.ccm.orrery.remote.feature.chat.domain.rowSummary
import dev.ccm.orrery.remote.feature.chat.domain.sessionAliases
import dev.ccm.orrery.remote.feature.chat.domain.showInboxSearch
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonObject

data class ChatRowUi(val row: ChatRow, val summary: RowSummary, val facts: ChatFacts) {
    val key: String get() = row.pane.key
}

data class ChatHomeContent(
    val waiting: List<ChatRowUi>,
    val rest: List<ChatRowUi>,
    val searchable: Boolean,
    val choices: List<ProjectChoice>,
    val recentDir: String?,
)

data class ChatHomeUi(
    val machineName: String = "",
    val link: LinkState = LinkState(),
    val role: DeviceRole = DeviceRole.Full,
    val chatEnabled: Boolean = false,
    val body: UiState<ChatHomeContent> = UiState.Loading,
) {
    val online: Boolean get() = link.isReady
    val canFull: Boolean get() = role.canFull
}

class ChatHomeInputs(val feed: ChatFeed, val query: String, val timedOut: Boolean)

class ChatHomeBuilder(private val text: (UiText) -> String) {
    private var lastWorkspace: JsonObject? = null
    private var lastAliasKey: String? = null
    private var lastModel: ChatWorkspace = ChatWorkspace.Empty

    @Synchronized
    fun workspaceOf(feed: ChatFeed): ChatWorkspace {
        val view = feed.view
        val aliases = sessionAliases(view.snapshot)
        val key = aliases.entries.joinToString(";") { "${it.key}|${it.value}" }
        if (view.workspace === lastWorkspace && key == lastAliasKey) return lastModel
        lastWorkspace = view.workspace
        lastAliasKey = key
        lastModel = ChatWorkspace.parse(view.workspace, aliases)
        return lastModel
    }

    fun build(input: ChatHomeInputs): ChatHomeUi {
        val feed = input.feed
        val view = feed.view
        val body: UiState<ChatHomeContent> = if (view.workspace == null) {
            if (input.timedOut && !feed.link.isReady) UiState.Error(text(UiText.Res(R.string.workspace_load_failed))) else UiState.Loading
        } else {
            UiState.Content(content(feed, input.query))
        }
        return ChatHomeUi(feed.machineName, feed.link, view.role, view.chatEnabled, body)
    }

    private fun content(feed: ChatFeed, query: String): ChatHomeContent {
        val view = feed.view
        val workspace = workspaceOf(feed)
        val rows = buildChatRows(workspace, view.snapshot, view.chatLast)
        val groups = groupChatRows(rows, query)
        fun ui(row: ChatRow): ChatRowUi {
            val facts = ChatFacts.of(view.snapshot, row.pane.terminalId)
            return ChatRowUi(row, rowSummary(row, facts), facts)
        }
        val choices = projectChoices(view.snapshot, workspace)
        return ChatHomeContent(
            waiting = groups.waiting.map(::ui),
            rest = groups.rest.map(::ui),
            searchable = showInboxSearch(rows.size, query),
            choices = choices,
            recentDir = recentProject(rows, choices),
        )
    }
}

fun ChatHomeUi.onlyTerminals(ids: Set<String>?): ChatHomeUi {
    if (ids == null) return this
    val content = (body as? UiState.Content)?.value ?: return this
    val keep = { row: ChatRowUi -> row.row.pane.terminalId in ids }
    return copy(body = UiState.Content(content.copy(waiting = content.waiting.filter(keep), rest = content.rest.filter(keep))))
}

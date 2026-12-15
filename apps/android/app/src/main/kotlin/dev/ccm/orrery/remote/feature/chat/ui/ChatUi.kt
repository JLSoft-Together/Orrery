package dev.ccm.orrery.remote.feature.chat.ui

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.chat.data.ChatFeed
import dev.ccm.orrery.remote.feature.chat.data.ChatReadState
import dev.ccm.orrery.remote.feature.chat.domain.ChatFacts
import dev.ccm.orrery.remote.feature.chat.domain.ChatPane
import dev.ccm.orrery.remote.feature.chat.domain.ChatWorkspace
import dev.ccm.orrery.remote.feature.chat.domain.contextPctOf
import dev.ccm.orrery.remote.feature.chat.domain.projectOf
import dev.ccm.orrery.remote.feature.chat.domain.sessionAliases
import dev.ccm.orrery.remote.remote.command.DangerRules
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.serialization.json.JsonObject

data class ChatContent(
    val pane: ChatPane,
    val project: String,
    val agentName: String,
    val contextPct: Int?,
    val facts: ChatFacts,
    val entries: List<ChatEntry>,
    val hasOlder: Boolean,
    val loadingOlder: Boolean,
    val root: String? = null,
)

data class ChatUi(
    val machineName: String = "",
    val link: LinkState = LinkState(),
    val online: Boolean = false,
    val role: DeviceRole = DeviceRole.Full,
    val unsupported: Boolean = false,
    val pane: ChatPane? = null,
    val body: UiState<ChatContent> = UiState.Loading,
    val rules: DangerRules = DangerRules.None,
)

class ChatUiBuilder(private val paneKey: String, private val text: (UiText) -> String) {
    private val entryCache = ChatEntryCache()
    private var lastHello: JsonObject? = null
    private var lastRules: DangerRules = DangerRules.None

    private fun rulesOf(hello: JsonObject?): DangerRules {
        if (hello === lastHello) return lastRules
        lastHello = hello
        lastRules = DangerRules.fromHello(hello)
        return lastRules
    }
    private var lastWorkspace: JsonObject? = null
    private var lastAliasKey: String? = null
    private var lastModel: ChatWorkspace = ChatWorkspace.Empty

    private fun workspaceOf(feed: ChatFeed): ChatWorkspace {
        val view = feed.view
        val aliases = sessionAliases(view.snapshot)
        val key = aliases.entries.joinToString(";") { "${it.key}|${it.value}" }
        if (view.workspace === lastWorkspace && key == lastAliasKey) return lastModel
        lastWorkspace = view.workspace
        lastAliasKey = key
        lastModel = ChatWorkspace.parse(view.workspace, aliases)
        return lastModel
    }

    fun build(feed: ChatFeed, read: ChatReadState): ChatUi {
        val view = feed.view
        val workspace = workspaceOf(feed)
        val tab = workspace.tabOfPane(paneKey)
        val pane = tab?.pane(paneKey)
        val items = read.log.view
        val body: UiState<ChatContent> = when {
            view.workspace == null -> UiState.Loading
            tab == null || pane == null -> UiState.Empty(text(UiText.Res(R.string.chat_gone)))
            read.loading && items.isEmpty() -> UiState.Loading
            read.error != null && items.isEmpty() -> UiState.Error(text(errorMessage(read.error)))
            else -> UiState.Content(
                ChatContent(
                    pane = pane,
                    project = projectOf(tab, pane),
                    agentName = if (pane.agent == "codex") "Codex" else "Claude",
                    contextPct = if (pane.isAgent) contextPctOf(view.snapshot, pane.terminalId) else null,
                    facts = ChatFacts.of(view.snapshot, pane.terminalId),
                    entries = entryCache.entries(items),
                    hasOlder = read.log.hasOlder,
                    loadingOlder = read.loadingOlder,
                    root = tab.project ?: pane.cwd,
                ),
            )
        }
        return ChatUi(feed.machineName, feed.link, feed.link.isReady, view.role, read.unsupported, pane, body, rulesOf(view.hello))
    }
}

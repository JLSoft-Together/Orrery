package dev.ccm.orrery.remote.feature.chat.di

import dev.ccm.orrery.remote.feature.actions.api.DangerController
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatHomeRoute
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.chat.api.machineHomeRoute
import dev.ccm.orrery.remote.feature.chat.ui.ChatFullNav
import dev.ccm.orrery.remote.feature.chat.ui.ChatFullScreen
import dev.ccm.orrery.remote.feature.chat.ui.ChatHomeFull
import dev.ccm.orrery.remote.feature.chat.ui.ChatHomeNav
import dev.ccm.orrery.remote.feature.chat.ui.ChatHomeViewModel
import dev.ccm.orrery.remote.feature.chat.ui.ChatNav
import dev.ccm.orrery.remote.feature.chat.ui.ChatViewModel
import dev.ccm.orrery.remote.feature.chat.ui.MoreActions
import dev.ccm.orrery.remote.feature.settings.api.SettingsRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import dev.ccm.orrery.remote.feature.workspace.api.OpenPaneRoute
import dev.ccm.orrery.remote.feature.viewers.api.ViewerMenuRoute
import dev.ccm.orrery.remote.feature.viewers.api.DiffRoute
import dev.ccm.orrery.remote.feature.workspace.api.PaneActionsRoute
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceRoute
import kotlinx.coroutines.launch

fun EntryProviderScope<NavKey>.chatEntries(graph: AppGraph, navigator: Navigator, onStates: () -> Unit = {}) {
    entry<ChatRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: ChatViewModel = viewModel(
            key = "chat-${route.machineId}-${route.paneKey}",
            factory = viewModelFactory {
                initializer {
                    ChatViewModel(route.machineId, route.paneKey, graph.chat.source, graph.chat.cache, graph.chat.detached, { it.resolve(resources) }, danger = DangerController(graph.dangerAuth), drafts = graph.drafts, queue = graph.outbox)
                }
            },
        )
        val nav = remember(navigator, route) {
            ChatFullNav(
                nav = ChatNav(
                    onBack = navigator::back,
                    onTerminal = { pane -> navigator.replace(TerminalRoute(route.machineId, pane.key, pane.sessionId)) },
                    onOpenFile = { card, file -> navigator.go(DiffRoute(route.machineId, card.root, file.path)) },
                ),
                onOpenTarget = { target ->
                    navigator.go(
                        if (target.chat) ChatRoute(route.machineId, target.paneKey) else TerminalRoute(route.machineId, target.paneKey, target.sessionId),
                    )
                },
                onRetryNow = { graph.host.find(route.machineId)?.connection?.retryNow() },
                onPaneActions = { paneKey -> navigator.go(PaneActionsRoute(route.machineId, paneKey)) },
            )
        }
        val initialDraft = remember(route) { graph.chatDrafts.take(route.machineId, route.paneKey).orEmpty() }
        ChatFullScreen(
            vm,
            nav,
            graph.clock::nowMillis,
            initialDraft = initialDraft,
            prompts = { a -> graph.prompts.Strip(route.machineId, route.paneKey, a.root, a.enabled, a.onInsert, a.onToast) },
            photo = { a -> graph.media.PhotoButton(route.machineId, a.root, a.enabled, a.onPath, a.onToast) },
            mic = { a -> graph.media.MicButton(a.enabled, a.draft.get, a.draft.set, a.onToast) },
            pending = { a -> graph.outbox.Pending(route.machineId, route.paneKey, { text -> a.draft.set(joinDraft(a.draft.get(), text)) }, Modifier) },
        )
    }
    entry<ChatHomeRoute> { route ->
        val resources = LocalContext.current.resources
        val vm: ChatHomeViewModel = viewModel(
            key = "chat-home-${route.machineId}",
            factory = viewModelFactory { initializer { ChatHomeViewModel(route.machineId, graph.chat.source, { it.resolve(resources) }) } },
        )
        val rows by remember(route.machineId) { graph.home.switcher.rows(route.machineId) }.collectAsStateWithLifecycle(emptyList())
        val nav = remember(navigator, route) {
            ChatHomeNav(
                onOpen = { target ->
                    navigator.go(
                        if (target.chat) ChatRoute(route.machineId, target.paneKey) else TerminalRoute(route.machineId, target.paneKey, target.sessionId),
                    )
                },
                onAdvancedNew = { navigator.go(OpenPaneRoute(route.machineId)) },
                onSwitch = { id ->
                    graph.appScope.launch { graph.home.switcher.switchTo(id) }
                    navigator.replace(machineHomeRoute(id, graph.host.find(id)?.store?.view?.value?.chatEnabled == true))
                },
                onStates = onStates,
                more = MoreActions(
                    onWorkspace = { navigator.go(WorkspaceRoute(route.machineId)) },
                    onTools = { root -> navigator.go(ViewerMenuRoute(route.machineId, root)) },
                    onSettings = { navigator.go(SettingsRoute(route.machineId)) },
                ),
                onLongPress = { paneKey -> navigator.go(PaneActionsRoute(route.machineId, paneKey)) },
            )
        }
        ChatHomeFull(vm, rows, nav, graph.clock::nowMillis, away = graph.away)
    }
}

internal fun joinDraft(current: String, restored: String): String = if (current.isBlank()) restored else current.trimEnd() + "\n" + restored

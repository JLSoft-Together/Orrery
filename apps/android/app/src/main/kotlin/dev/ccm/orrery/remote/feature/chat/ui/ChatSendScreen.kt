package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.feature.actions.api.DangerConfirmHost
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost
import dev.ccm.orrery.remote.feature.actions.api.StopPromptHost
import dev.ccm.orrery.remote.feature.chat.domain.OpenTarget
import kotlinx.coroutines.launch

class PromptSlotArgs(
    val root: String?,
    val enabled: Boolean,
    val onInsert: (String) -> Boolean,
    val onToast: (UiText) -> Unit,
)

class PhotoSlotArgs(
    val root: String?,
    val enabled: Boolean,
    val onPath: (String) -> Unit,
    val onToast: (UiText) -> Unit,
)

class MicSlotArgs(
    val enabled: Boolean,
    val draft: ComposerDraft,
    val onToast: (UiText) -> Unit,
)

class PendingSlotArgs(
    val draft: ComposerDraft,
)

class ChatFullNav(
    val nav: ChatNav,
    val onOpenTarget: (OpenTarget) -> Unit,
    val onRetryNow: () -> Unit,
    val onPaneActions: ((String) -> Unit)? = null,
    val onTools: ((String) -> Unit)? = null,
)

private const val SHEET_NONE = 0
private const val SHEET_SESSION = 1
private const val SHEET_PLUS = 2

@Composable
fun ChatFullScreen(
    vm: ChatViewModel,
    nav: ChatFullNav,
    nowMillis: () -> Long,
    modifier: Modifier = Modifier,
    composerSlots: ComposerSlots = ComposerSlots(),
    prompts: (@Composable (PromptSlotArgs) -> Unit)? = null,
    photo: (@Composable (PhotoSlotArgs) -> Unit)? = null,
    mic: (@Composable (MicSlotArgs) -> Unit)? = null,
    pending: (@Composable (PendingSlotArgs) -> Unit)? = null,
    initialDraft: String = "",
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val outbox by vm.outbox.collectAsStateWithLifecycle()
    val sent by vm.sent.collectAsStateWithLifecycle()
    val busy by vm.busy.collectAsStateWithLifecycle()
    var sheet by rememberSaveable { mutableStateOf(SHEET_NONE) }
    val listState = rememberLazyListState()
    val scope = rememberCoroutineScope()
    val resources = LocalContext.current.resources
    LaunchedEffect(vm) { vm.opens.collect { nav.onOpenTarget(it) } }
    var restored by remember { mutableStateOf<String?>(null) }
    var restoredLoaded by remember { mutableStateOf(false) }
    LaunchedEffect(vm) {
        restored = vm.restoredDraft()
        restoredLoaded = true
    }
    LifecycleEventEffect(Lifecycle.Event.ON_STOP) { vm.flushDraft() }
    val content = (ui.body as? UiState.Content)?.value
    val terminal: () -> Unit = { ui.pane?.let(nav.nav.onTerminal) }
    val chatNav = remember(nav, vm) {
        ChatNav(
            onBack = nav.nav.onBack,
            onTerminal = nav.nav.onTerminal,
            onOpenFile = nav.nav.onOpenFile ?: { _, _ -> vm.runner.toast(UiText.Res(R.string.workspace_soon_body)) },
        )
    }
    val slots = ChatSlots(
        header = { c, back -> ChatHeader(c, ui.online, back, onMore = { sheet = SHEET_SESSION }) },
        strip = { ReconnectStrip(vm.machineId, ui.link, nowMillis, nav.onRetryNow) },
        composer = { c ->
            val agent = c.agentName
            val role = ui.role
            ChatComposer(
                hint = when {
                    !role.canChat -> stringResource(R.string.role_view_only)
                    c.pane.isAsked -> stringResource(R.string.chat_reply_to, agent)
                    else -> stringResource(R.string.chat_message, agent)
                },
                enabled = role.canChat,
                working = c.pane.isRunning,
                initial = initialDraft,
                restored = restored,
                onDraft = if (restoredLoaded) vm::draftChanged else null,
                actions = ComposerActions(
                    onSubmit = { text, accepted ->
                        vm.submit(text) {
                            accepted()
                            scope.launch { listState.animateScrollToItem(0) }
                        }
                    },
                    onStop = vm::stop,
                    onPlus = { sheet = SHEET_PLUS },
                ),
                chips = if (c.entries.isEmpty() && outbox.isEmpty()) {
                    listOf(
                        stringResource(R.string.chat_chip_summary),
                        stringResource(R.string.chat_chip_test),
                        stringResource(R.string.chat_chip_git),
                        stringResource(R.string.chat_chip_typecheck),
                    )
                } else {
                    emptyList()
                },
                slots = ComposerSlots(
                    leading = composerSlots.leading,
                    pending = composerSlots.pending ?: pending?.let { slot -> { draft -> slot(PendingSlotArgs(draft)) } },
                    trailing = composerSlots.trailing,
                    strip = {
                        MenuUndoHost(vm.answerer, Modifier.padding(bottom = 8.dp))
                        composerSlots.strip?.invoke()
                    },
                    prompts = composerSlots.prompts ?: prompts?.let { slot ->
                        { insert -> slot(PromptSlotArgs(c.root, role.canChat, insert, vm.runner::toast)) }
                    },
                    photo = composerSlots.photo ?: photo?.let { slot ->
                        { onPath -> slot(PhotoSlotArgs(c.root, role.canChat, onPath, vm.runner::toast)) }
                    },
                    mic = composerSlots.mic ?: mic?.let { slot ->
                        { draft -> slot(MicSlotArgs(role.canChat, draft, vm.runner::toast)) }
                    },
                ),
            )
        },
        list = ChatListSlots(
            outbox = {
                for (item in outbox.asReversed()) {
                    item(key = "chat-out-${item.id}", contentType = "out") { OutboxBubble(item, onResend = { vm.resend(item.id) }) }
                }
            },
            ask = { c ->
                val menu = c.pane.menu
                if (menu != null) {
                    item(key = "chat-ask-${menu.sig}", contentType = "ask") {
                        AskCard(
                            menu = menu,
                            enabled = ui.online && ui.role.canChat && !busy,
                            actions = AskActions(onPick = vm::answer, onTerminal = { nav.nav.onTerminal(c.pane) }),
                            command = c.facts.toolSummary,
                            sentLabel = sent?.takeIf { it.sig == menu.sig }?.label,
                        )
                    }
                } else if (c.pane.isAsked) {
                    item(key = "chat-wait", contentType = "wait") { WaitCard(resources.waitLabel(c.pane.waitText), onTerminal = { nav.nav.onTerminal(c.pane) }) }
                }
            },
            pending = outbox.isNotEmpty() || content?.pane?.menu != null,
        ),
    )
    Box(modifier.fillMaxSize()) {
        ChatScreen(vm, chatNav, nowMillis, Modifier, slots, listState)
        StopPromptHost(vm.stopper)
        DangerConfirmHost(vm.danger)
        when (sheet) {
            SHEET_SESSION -> ChatSessionSheet(
                title = ui.pane?.title.orEmpty(),
                root = content?.pane?.cwd,
                actions = SessionSheetActions(
                    onTerminal = if (content?.pane?.isAgent == true) terminal else null,
                    onPaneActions = nav.onPaneActions?.let { open -> { ui.pane?.let { open(it.key) } } },
                    onTools = nav.onTools,
                ),
                onDismiss = { sheet = SHEET_NONE },
            )
            SHEET_PLUS -> ChatPlusSheet(
                cwd = content?.pane?.cwd,
                onNewShell = vm::openShell,
                onTerminal = terminal,
                onDismiss = { sheet = SHEET_NONE },
            )
        }
    }
}

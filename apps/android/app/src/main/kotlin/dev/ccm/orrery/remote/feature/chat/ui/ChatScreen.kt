package dev.ccm.orrery.remote.feature.chat.ui

import android.content.ClipData
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import dev.ccm.orrery.remote.core.perf.TrackJank
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.ClipEntry
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonLines
import dev.ccm.orrery.remote.core.kit.StateHost
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ChatFile
import dev.ccm.orrery.remote.feature.chat.domain.ChatFiles
import dev.ccm.orrery.remote.feature.chat.domain.ChatPane
import kotlinx.coroutines.launch

class ChatNav(
    val onBack: () -> Unit,
    val onTerminal: (ChatPane) -> Unit,
    val onOpenFile: ((ChatFiles, ChatFile) -> Unit)? = null,
)

class ChatSlots(
    val header: (@Composable (ChatContent?, () -> Unit) -> Unit)? = null,
    val strip: @Composable () -> Unit = {},
    val composer: @Composable (ChatContent) -> Unit = {},
    val list: ChatListSlots = ChatListSlots(),
)

@Composable
fun ChatScreen(
    vm: ChatViewModel,
    nav: ChatNav,
    nowMillis: () -> Long,
    modifier: Modifier = Modifier,
    slots: ChatSlots = ChatSlots(),
    listState: LazyListState = rememberLazyListState(),
) {
    TrackJank("chat")
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    LifecycleResumeEffect(vm) {
        vm.resume()
        onPauseOrDispose { vm.pause() }
    }
    LaunchedEffect(ui.unsupported, ui.pane) {
        val pane = ui.pane
        if (ui.unsupported && pane != null) nav.onTerminal(pane)
    }
    ChatScreenBody(ui, vm, nav, nowMillis, slots, snack, modifier, listState)
}

@Composable
fun ChatScreenBody(
    ui: ChatUi,
    vm: ChatViewModel,
    nav: ChatNav,
    nowMillis: () -> Long,
    slots: ChatSlots,
    snack: SnackbarHostState,
    modifier: Modifier = Modifier,
    listState: LazyListState = rememberLazyListState(),
) {
    val clipboard = LocalClipboard.current
    val scope = rememberCoroutineScope()
    val copied = UiText.Res(R.string.chat_copied)
    val minute by rememberMinuteNow(nowMillis)
    val content = (ui.body as? UiState.Content)?.value
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        Column(Modifier.fillMaxSize()) {
            val header = slots.header
            if (header != null) header(content, nav.onBack) else ChatHeaderBar(content, nav.onBack)
            slots.strip()
            StateHost(
                state = ui.body,
                onRetry = vm::retry,
                modifier = Modifier.weight(1f),
                loading = { SkeletonLines() },
            ) { loaded ->
                ChatList(
                    content = loaded,
                    nowMillis = minute,
                    actions = ChatListActions(
                        onLoadOlder = vm::loadOlder,
                        onTerminal = { nav.onTerminal(loaded.pane) },
                        onOpenFile = nav.onOpenFile,
                        onCopyCode = { code ->
                            scope.launch {
                                clipboard.setClipEntry(ClipEntry(ClipData.newPlainText("code", code)))
                                vm.runner.toast(copied)
                            }
                        },
                    ),
                    slots = slots.list,
                    state = listState,
                )
            }
            if (content != null) slots.composer(content)
        }
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun ChatHeaderBar(content: ChatContent?, onBack: () -> Unit, modifier: Modifier = Modifier) {
    OrreryTopBar(
        title = content?.pane?.title.orEmpty(),
        subtitle = content?.let { stringResource(R.string.chat_agent_at, it.agentName, it.project) },
        onBack = onBack,
        backDescription = stringResource(R.string.back),
        modifier = modifier,
        actions = {
            val pct = content?.contextPct
            if (pct != null) {
                Text(
                    text = stringResource(R.string.chat_context, pct),
                    style = Orrery.type.caption,
                    modifier = Modifier.padding(end = 12.dp),
                )
            }
        },
    )
}

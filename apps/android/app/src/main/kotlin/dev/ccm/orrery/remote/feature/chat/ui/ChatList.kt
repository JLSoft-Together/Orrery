package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ChatFile
import dev.ccm.orrery.remote.feature.chat.domain.ChatFiles
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.map
import androidx.compose.runtime.snapshotFlow

class ChatListActions(
    val onLoadOlder: () -> Unit,
    val onTerminal: () -> Unit,
    val onOpenFile: ((ChatFiles, ChatFile) -> Unit)? = null,
    val onCopyCode: ((String) -> Unit)? = null,
)

class ChatListSlots(
    val outbox: LazyListScope.() -> Unit = {},
    val ask: (LazyListScope.(ChatContent) -> Unit)? = null,
    val pending: Boolean = false,
)

private const val NEAR_TOP_ITEMS = 6

@Composable
fun ChatList(
    content: ChatContent,
    nowMillis: Long,
    actions: ChatListActions,
    modifier: Modifier = Modifier,
    slots: ChatListSlots = ChatListSlots(),
    state: LazyListState = rememberLazyListState(),
) {
    val entries = content.entries
    val pane = content.pane
    val resources = LocalContext.current.resources
    val live = pane.isRunning
    val asked = pane.isAsked
    if (entries.isEmpty() && !live && !asked && !content.hasOlder && !slots.pending) {
        Greeting(pane.agent, content.agentName, content.project, modifier)
        return
    }
    val n = entries.size
    PinToBottom(state, n)
    NearTopLoader(state, content.hasOlder, actions.onLoadOlder)
    LazyColumn(
        modifier = modifier.fillMaxSize().testTag("chat-list"),
        state = state,
        reverseLayout = true,
        contentPadding = PaddingValues(start = 20.dp, top = 12.dp, end = 20.dp, bottom = 28.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        if (live) {
            item(key = "chat-live", contentType = "live") {
                val text = remember(content.facts.tool, content.facts.toolSummary) { resources.liveText(content.facts.tool, content.facts.toolSummary) }
                LiveLine(text, content.facts.toolSinceMillis ?: content.facts.statusSinceMillis, nowMillis)
            }
        }
        if (slots.ask != null) {
            slots.ask.invoke(this, content)
        } else if (asked) {
            item(key = "chat-wait", contentType = "wait") { WaitLine(resources.waitLabel(pane.waitText)) }
        }
        slots.outbox(this)
        items(count = n, key = { entries[n - 1 - it].key }, contentType = { entries[n - 1 - it].type }) { index ->
            EntryView(entries[n - 1 - index], actions)
        }
        if (content.hasOlder) {
            item(key = "chat-older", contentType = "older") {
                Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
                    OrreryButton(
                        label = stringResource(R.string.chat_older),
                        onClick = actions.onLoadOlder,
                        kind = ButtonKind.Ghost,
                        expand = false,
                        loading = content.loadingOlder,
                    )
                }
            }
        }
    }
}

@Composable
private fun EntryView(entry: ChatEntry, actions: ChatListActions) {
    when (entry) {
        is ChatEntry.Me -> MeBubble(entry.item.text)
        is ChatEntry.Ai -> AiText(entry, onTerminal = actions.onTerminal, onCopyCode = actions.onCopyCode)
        is ChatEntry.Tools -> ToolsLine(entry.item)
        is ChatEntry.Files -> FilesCard(entry.item, onOpen = actions.onOpenFile?.let { open -> { file -> open(entry.item, file) } })
        is ChatEntry.Sys -> SysLine(entry.item)
    }
}

@Composable
private fun PinToBottom(state: LazyListState, count: Int) {
    var previous by remember { mutableIntStateOf(count) }
    LaunchedEffect(count) {
        val added = count - previous
        previous = count
        if (added > 0 && state.firstVisibleItemIndex <= added + 1) state.scrollToItem(0)
    }
}

@Composable
private fun NearTopLoader(state: LazyListState, hasOlder: Boolean, onLoadOlder: () -> Unit) {
    LaunchedEffect(state, hasOlder) {
        if (!hasOlder) return@LaunchedEffect
        snapshotFlow {
            val info = state.layoutInfo
            val last = info.visibleItemsInfo.lastOrNull()?.index ?: -1
            (info.totalItemsCount > 0 && last >= info.totalItemsCount - NEAR_TOP_ITEMS) to info.totalItemsCount
        }
            .distinctUntilChanged()
            .map { it.first }
            .filter { it }
            .collect { onLoadOlder() }
    }
}

@Composable
private fun Greeting(agent: String?, agentName: String, project: String, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    Box(modifier.fillMaxSize().testTag("chat-empty"), contentAlignment = Alignment.Center) {
        Column(Modifier.padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = stringResource(R.string.chat_hello),
                style = Orrery.type.headline.copy(fontSize = 34.sp, lineHeight = 41.sp, color = colors.accent),
                textAlign = TextAlign.Center,
            )
            Spacer(Modifier.height(10.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                ChatGlyph(agent, size = 18.dp)
                Spacer(Modifier.width(6.dp))
                Text(text = stringResource(R.string.chat_agent_at, agentName, project), style = Orrery.type.body.copy(fontSize = 15.sp, color = colors.inkMuted), modifier = Modifier.weight(1f, fill = false))
            }
        }
    }
}

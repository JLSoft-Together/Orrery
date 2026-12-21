package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.MoreHoriz
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.core.kit.OrrerySearchField
import dev.ccm.orrery.remote.core.kit.SkeletonRows
import dev.ccm.orrery.remote.core.kit.StateHost
import dev.ccm.orrery.remote.core.kit.UiState
import dev.ccm.orrery.remote.core.kit.ToastEffect
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.OpenTarget
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchChip
import dev.ccm.orrery.remote.feature.home.api.MachineSwitchSheet
import dev.ccm.orrery.remote.feature.home.api.SwitchRow

class ChatHomeNav(
    val onOpen: (OpenTarget) -> Unit,
    val onAdvancedNew: () -> Unit,
    val onSwitch: (String) -> Unit,
    val onStates: () -> Unit,
    val more: MoreActions = MoreActions(),
    val onLongPress: ((String) -> Unit)? = null,
)

class ChatHomeSlots(
    val strip: @Composable () -> Unit = {},
    val top: LazyListScope.() -> Unit = {},
    val footer: (@Composable (ChatRowUi) -> Unit)? = null,
)

@Composable
fun ChatHomeScreen(
    vm: ChatHomeViewModel,
    rows: List<SwitchRow>,
    nav: ChatHomeNav,
    nowMillis: () -> Long,
    modifier: Modifier = Modifier,
    slots: ChatHomeSlots = ChatHomeSlots(),
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val snack = remember { SnackbarHostState() }
    ToastEffect(vm.runner.toasts, snack)
    LaunchedEffect(vm) { vm.opens.collect { nav.onOpen(it) } }
    Box(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        ChatHomeBody(ui, rows, nav, slots, nowMillis, vm::setQuery, vm::retry, { preset, dir -> vm.openNew(preset, dir) }, { vm.targetOf(it) })
        OrreryToastHost(snack, Modifier.align(Alignment.BottomCenter))
    }
}

@Composable
fun ChatHomeBody(
    ui: ChatHomeUi,
    rows: List<SwitchRow>,
    nav: ChatHomeNav,
    slots: ChatHomeSlots,
    nowMillis: () -> Long,
    onQuery: (String) -> Unit,
    onRetry: () -> Unit,
    onNew: (String, String) -> Unit,
    targetOf: (ChatRowUi) -> OpenTarget,
) {
    var switchOpen by rememberSaveable { mutableStateOf(false) }
    var moreOpen by rememberSaveable { mutableStateOf(false) }
    var newOpen by rememberSaveable { mutableStateOf(false) }
    val content = (ui.body as? UiState.Content)?.value
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        Row(Modifier.fillMaxWidth().height(56.dp).padding(start = 8.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            MachineSwitchChip(rows = rows, onClick = { switchOpen = true })
            Spacer(Modifier.weight(1f))
            OrreryIconButton(Icons.Rounded.MoreHoriz, stringResource(R.string.chat_more_title), onClick = { moreOpen = true }, modifier = Modifier.testTag("home-more"))
            OrreryIconButton(
                icon = Icons.Rounded.Add,
                contentDescription = stringResource(if (ui.canFull) R.string.chat_new_session else R.string.role_need_full),
                onClick = { newOpen = true },
                enabled = ui.online && ui.canFull,
                modifier = Modifier.testTag("home-new"),
            )
        }
        slots.strip()
        StateHost(
            state = ui.body,
            onRetry = onRetry,
            modifier = Modifier.weight(1f),
            loading = { SkeletonRows(count = 6) },
        ) { loaded ->
            InboxList(loaded, nowMillis, onQuery, slots, nav, targetOf)
        }
    }
    if (switchOpen) {
        MachineSwitchSheet(
            rows = rows,
            onPick = { switchOpen = false; nav.onSwitch(it) },
            onStates = { switchOpen = false; nav.onStates() },
            onDismiss = { switchOpen = false },
        )
    }
    if (moreOpen) ChatMoreSheet(nav.more, content?.recentDir) { moreOpen = false }
    if (newOpen && content != null) {
        NewSessionSheet(
            choices = content.choices,
            initial = content.recentDir,
            onPick = { preset, dir -> newOpen = false; onNew(preset, dir) },
            onAdvanced = { newOpen = false; nav.onAdvancedNew() },
            onDismiss = { newOpen = false },
        )
    }
}

@Composable
private fun InboxList(
    content: ChatHomeContent,
    nowMillis: () -> Long,
    onQuery: (String) -> Unit,
    slots: ChatHomeSlots,
    nav: ChatHomeNav,
    targetOf: (ChatRowUi) -> OpenTarget,
) {
    var query by rememberSaveable { mutableStateOf("") }
    val now by rememberMinuteNow(nowMillis)
    val colors = Orrery.colors
    LazyColumn(
        Modifier.fillMaxSize().testTag("chat-home-list"),
        contentPadding = navBarContentPadding(start = 16.dp, top = 6.dp, end = 16.dp, bottom = 32.dp),
    ) {
        if (content.searchable) {
            item(key = "search", contentType = "search") {
                OrrerySearchField(
                    value = query,
                    onValueChange = { query = it; onQuery(it) },
                    placeholder = stringResource(R.string.chat_search_hint),
                    clearDescription = stringResource(R.string.chat_search),
                    modifier = Modifier.padding(bottom = 8.dp).testTag("home-search-input"),
                )
            }
        }
        slots.top(this)
        if (content.waiting.isNotEmpty()) {
            item(key = "waiting-head", contentType = "head") {
                Text(
                    text = stringResource(R.string.chat_waiting_group, content.waiting.size),
                    style = Orrery.type.label.copy(color = colors.waiting, fontWeight = FontWeight.SemiBold),
                    modifier = Modifier.padding(start = 12.dp, top = 22.dp, end = 4.dp, bottom = 8.dp).testTag("home-group-waiting"),
                )
            }
            item(key = "waiting", contentType = "group") { RowGroup(content.waiting, now, nav, slots, targetOf, accent = true) }
        }
        if (content.rest.isNotEmpty()) {
            item(key = "recent-head", contentType = "head") {
                Text(
                    text = stringResource(R.string.chat_recent_group),
                    style = Orrery.type.label,
                    modifier = Modifier.padding(start = 12.dp, top = 22.dp, end = 12.dp, bottom = 8.dp).testTag("home-group-recent"),
                )
            }
            item(key = "recent", contentType = "group") { RowGroup(content.rest, now, nav, slots, targetOf, accent = false) }
        }
        if (content.waiting.isEmpty() && content.rest.isEmpty()) {
            item(key = "empty", contentType = "empty") {
                Text(
                    text = stringResource(if (query.isBlank()) R.string.chat_no_sessions else R.string.chat_no_match),
                    style = Orrery.type.body,
                    textAlign = TextAlign.Center,
                    modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp).testTag("home-empty"),
                )
            }
        }
    }
}

@Composable
private fun RowGroup(
    items: List<ChatRowUi>,
    now: Long,
    nav: ChatHomeNav,
    slots: ChatHomeSlots,
    targetOf: (ChatRowUi) -> OpenTarget,
    accent: Boolean,
) {
    RowCard(accent = if (accent) Orrery.colors.waiting else null) {
        for (item in items) {
            key(item.key) {
                ChatInboxRow(
                    item = item,
                    nowMillis = now,
                    onClick = { nav.onOpen(targetOf(item)) },
                    onLongClick = nav.onLongPress?.let { press -> { press(item.row.pane.key) } },
                    footer = slots.footer?.let { footer -> { footer(item) } },
                )
            }
        }
    }
}

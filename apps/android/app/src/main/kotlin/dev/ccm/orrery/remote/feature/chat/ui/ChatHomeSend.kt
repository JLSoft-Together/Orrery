package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.feature.actions.api.MenuUndoHost
import dev.ccm.orrery.remote.feature.away.api.AwayEntry
import dev.ccm.orrery.remote.feature.chat.domain.rowMenuPlan
import dev.ccm.orrery.remote.feature.home.api.SwitchRow

@Composable
fun ChatHomeFull(
    vm: ChatHomeViewModel,
    rows: List<SwitchRow>,
    nav: ChatHomeNav,
    nowMillis: () -> Long,
    away: AwayEntry? = null,
    modifier: Modifier = Modifier,
) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val sentRows by vm.sentRows.collectAsStateWithLifecycle()
    val busy by vm.busy.collectAsStateWithLifecycle()
    LaunchedEffect(vm, away) { away?.ids(vm.machineId)?.collect(vm::setAwayIds) }
    val slots = ChatHomeSlots(
        top = { if (away != null) item(key = "away", contentType = "away") { away.Slot(vm.machineId) } },
        strip = { MenuUndoHost(vm.answerer, Modifier.padding(horizontal = 16.dp)) },
        footer = { item ->
            val plan = rowMenuPlan(item.row.pane)
            if (plan != null) {
                RowMenuReply(
                    plan = plan,
                    enabled = ui.online && ui.role.canChat && !busy,
                    sentLabel = sentRows[item.key]?.takeIf { it.sig == plan.menu.sig }?.label,
                    onPick = { vm.answer(item.key, it) },
                    onOpen = { nav.onOpen(vm.targetOf(item)) },
                )
            }
        },
    )
    ChatHomeScreen(vm, rows, nav, nowMillis, modifier, slots)
}

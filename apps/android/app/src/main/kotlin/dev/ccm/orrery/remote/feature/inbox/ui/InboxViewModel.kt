package dev.ccm.orrery.remote.feature.inbox.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.inbox.data.InboxSource
import dev.ccm.orrery.remote.feature.inbox.domain.InboxRow
import dev.ccm.orrery.remote.feature.inbox.domain.buildInboxRows
import dev.ccm.orrery.remote.feature.inbox.domain.groupInboxRows
import dev.ccm.orrery.remote.feature.inbox.domain.parseInboxWorkspace
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn

data class InboxUi(
    val loading: Boolean = true,
    val groups: List<Pair<String, List<InboxRow>>> = emptyList(),
    val chatEnabled: Boolean = false,
)

class InboxViewModel(val machineId: String, source: InboxSource) : ViewModel() {
    val ui: StateFlow<InboxUi> = source.machine(machineId)
        .map { feed ->
            val ws = parseInboxWorkspace(feed.view.workspace)
            InboxUi(
                loading = !ws.loaded,
                groups = groupInboxRows(buildInboxRows(ws)),
                chatEnabled = feed.view.chatEnabled,
            )
        }
        .flowOn(Dispatchers.Default)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(5_000), InboxUi())
}

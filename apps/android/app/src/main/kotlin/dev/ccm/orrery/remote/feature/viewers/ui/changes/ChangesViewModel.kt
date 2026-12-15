package dev.ccm.orrery.remote.feature.viewers.ui.changes

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import dev.ccm.orrery.remote.feature.viewers.domain.ChangesStatus
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.strFields
import kotlinx.coroutines.flow.StateFlow

fun diffOrder(status: ChangesStatus): List<ChangeEntry> {
    val seen = HashSet<String>()
    return (status.staged + status.unstaged).filter { seen.add(it.path) }
}

class ChangesViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
) : ViewModel() {
    private val api = source.api(machineId)
    private val loader = AsyncLoader(
        scope = viewModelScope,
        load = { ChangesStatus.parse(api.map("git.status", strFields("root" to root))) },
        events = api.events,
        reloadOn = { event -> changedUnder(event, "git.changed", root) },
    )

    val state: StateFlow<AsyncState<ChangesStatus>> = loader.state

    init {
        api.watch("git", root)
    }

    fun reload() = loader.reload()

    override fun onCleared() {
        api.unwatch("git", root)
        loader.close()
    }
}

package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.lifecycle.ViewModel
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.git.CommitDetail
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.flow.StateFlow
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

class CommitViewModel(
    val machineId: String,
    val root: String,
    val hash: String,
    source: ViewerSource,
) : ViewModel() {
    private val api = source.api(machineId)
    private val loader = AsyncLoader(
        scope = viewModelScope,
        load = {
            CommitDetail.parse(
                api.map(
                    "log.commit",
                    buildJsonObject {
                        put("root", root)
                        put("hash", hash)
                    },
                ),
            )
        },
    )

    val state: StateFlow<AsyncState<CommitDetail>> = loader.state

    fun reload() = loader.reload()

    override fun onCleared() = loader.close()
}

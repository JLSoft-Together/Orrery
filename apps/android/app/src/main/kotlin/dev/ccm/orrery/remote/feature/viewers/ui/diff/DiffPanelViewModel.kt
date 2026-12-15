package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffDoc
import dev.ccm.orrery.remote.feature.viewers.domain.diff.DiffRequest
import dev.ccm.orrery.remote.feature.viewers.domain.diff.GIT_DIFF
import dev.ccm.orrery.remote.feature.viewers.domain.diff.parseDiffDoc
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject

fun gitDiffRequest(root: String, path: String): DiffRequest = DiffRequest(
    path = path,
    type = GIT_DIFF,
    fields = buildJsonObject {
        put("root", JsonPrimitive(root))
        put("path", JsonPrimitive(path))
    },
    root = root,
)

fun diffRequestOf(root: String, path: String, type: String, extra: Map<String, String>): DiffRequest =
    if (type == GIT_DIFF && extra.isEmpty()) {
        gitDiffRequest(root, path)
    } else {
        DiffRequest(
            path = path,
            type = type,
            fields = buildJsonObject { for ((k, v) in extra) put(k, JsonPrimitive(v)) },
            root = root.takeIf { type == GIT_DIFF },
        )
    }

class DiffPanelViewModel(
    machineId: String,
    val request: DiffRequest,
    source: ViewerSource,
    work: CoroutineDispatcher = Dispatchers.Default,
) : ViewModel() {
    private val api = source.api(machineId)
    private val loader = AsyncLoader(
        scope = viewModelScope,
        load = { parseOffMain(work) },
        events = if (request.root == null) null else api.events,
        reloadOn = { event -> request.root != null && changedUnder(event, "git.changed", request.root) },
    )

    val state: StateFlow<AsyncState<DiffDoc>> = loader.state

    private suspend fun parseOffMain(work: CoroutineDispatcher): DiffDoc {
        val data = api.map(request.type, request.fields)
        return withContext(work) { parseDiffDoc(data) }
    }

    fun retry() = loader.reload()

    override fun onCleared() = loader.close()
}

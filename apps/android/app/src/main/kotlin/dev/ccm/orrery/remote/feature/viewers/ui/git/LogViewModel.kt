package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.git.LOG_PRELOAD_DISTANCE
import dev.ccm.orrery.remote.feature.viewers.domain.git.LogCommit
import dev.ccm.orrery.remote.feature.viewers.domain.git.LogPageData
import dev.ccm.orrery.remote.feature.viewers.domain.git.logPageFields
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

const val LOG_DEBOUNCE_MILLIS = 500L

data class LogUi(
    val commits: List<LogCommit> = emptyList(),
    val more: Boolean = false,
    val loading: Boolean = true,
    val error: Throwable? = null,
)

class LogViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
    private val debounceMillis: Long = LOG_DEBOUNCE_MILLIS,
) : ViewModel() {
    private val api = source.api(machineId)
    private val flow = MutableStateFlow(LogUi())
    private var generation = 0
    private var job: Job? = null
    private var debounce: Job? = null

    val ui: StateFlow<LogUi> = flow.asStateFlow()

    init {
        api.watch("git", root)
        api.events.filter { changedUnder(it, "git.changed", root) }.onEach {
            debounce?.cancel()
            debounce = viewModelScope.launch {
                delay(debounceMillis)
                reload()
            }
        }.launchIn(viewModelScope)
        reload()
    }

    fun reload() = load(append = false)

    fun loadMore() {
        val current = flow.value
        if (current.more && !current.loading) load(append = true)
    }

    fun onVisible(lastIndex: Int) {
        if (lastIndex >= flow.value.commits.size - LOG_PRELOAD_DISTANCE) loadMore()
    }

    private fun load(append: Boolean) {
        val gen = ++generation
        job?.cancel()
        flow.update { it.copy(loading = true) }
        val skip = if (append) flow.value.commits.size else 0
        job = viewModelScope.launch {
            try {
                val page = LogPageData.parse(api.map("log.page", logPageFields(root, skip)))
                if (gen != generation) return@launch
                flow.update { ui ->
                    LogUi(commits = if (append) ui.commits + page.commits else page.commits, more = page.more, loading = false)
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                if (gen == generation) flow.update { it.copy(error = error, loading = false) }
            }
        }
    }

    override fun onCleared() {
        api.unwatch("git", root)
    }
}

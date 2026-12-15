package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.ChangesStatus
import dev.ccm.orrery.remote.feature.viewers.domain.DirEntry
import dev.ccm.orrery.remote.feature.viewers.domain.ExplorerRow
import dev.ccm.orrery.remote.feature.viewers.domain.FileList
import dev.ccm.orrery.remote.feature.viewers.domain.GitMarks
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.fuzzyFilter
import dev.ccm.orrery.remote.feature.viewers.domain.gitMarks
import dev.ccm.orrery.remote.feature.viewers.domain.strFields
import dev.ccm.orrery.remote.feature.viewers.domain.visibleRows
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class ExplorerUi(
    val rows: List<ExplorerRow> = emptyList(),
    val rootLoaded: Boolean = false,
    val rootError: Throwable? = null,
    val expanded: Set<String> = emptySet(),
    val busy: Set<String> = emptySet(),
    val marks: GitMarks = GitMarks(),
    val searching: Boolean = false,
    val query: String = "",
    val hits: List<String> = emptyList(),
    val truncated: Boolean = false,
    val refreshing: Boolean = false,
)

private data class Core(
    val children: Map<String, List<DirEntry>> = emptyMap(),
    val expanded: Set<String> = emptySet(),
    val busy: Set<String> = emptySet(),
    val rootError: Throwable? = null,
    val marks: GitMarks = GitMarks(),
    val searching: Boolean = false,
    val query: String = "",
    val refreshing: Boolean = false,
)

const val EXPLORER_DEBOUNCE_MILLIS = 400L

class ExplorerViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
    work: CoroutineDispatcher = Dispatchers.Default,
    private val debounceMillis: Long = EXPLORER_DEBOUNCE_MILLIS,
) : ViewModel() {
    private val api = source.api(machineId)
    private val core = MutableStateFlow(Core())
    private var debounce: Job? = null
    private var filesStale = false
    private var memo: Triple<List<String>, String, List<String>>? = null

    val files: AsyncLoader<FileList> = AsyncLoader(viewModelScope, ::loadFiles, autoStart = false)

    val ui: StateFlow<ExplorerUi> = combine(core, files.state) { c, f ->
        val list = f.data
        ExplorerUi(
            rows = visibleRows(c.children, c.expanded, root),
            rootLoaded = c.children.containsKey(root),
            rootError = c.rootError,
            expanded = c.expanded,
            busy = c.busy,
            marks = c.marks,
            searching = c.searching,
            query = c.query,
            hits = if (c.searching && list != null) hitsOf(list.files, c.query.trim()) else emptyList(),
            truncated = list?.truncated == true,
            refreshing = c.refreshing,
        )
    }.flowOn(work).stateIn(viewModelScope, SharingStarted.Eagerly, ExplorerUi())

    init {
        api.watch("fs", root)
        api.watch("git", root)
        api.events.onEach { event ->
            if (changedUnder(event, "fs.changed", root) || changedUnder(event, "git.changed", root)) {
                debounce?.cancel()
                debounce = viewModelScope.launch {
                    delay(debounceMillis)
                    refresh()
                }
            }
        }.launchIn(viewModelScope)
        viewModelScope.launch { loadDir(root) }
        viewModelScope.launch { loadStatus() }
    }

    private fun hitsOf(all: List<String>, query: String): List<String> {
        if (query.isEmpty()) return emptyList()
        val cached = memo
        if (cached != null && cached.first === all && cached.second == query) return cached.third
        val hits = fuzzyFilter(all, query)
        memo = Triple(all, query, hits)
        return hits
    }

    private suspend fun loadFiles(): FileList {
        val list = FileList.parse(api.map("fs.files", strFields("root" to root)))
        filesStale = false
        return list
    }

    private suspend fun loadDir(dir: String) {
        core.update { it.copy(busy = it.busy + dir) }
        try {
            val reply = api.call("fs.list", strFields("root" to root, "dir" to dir))
            val data = (reply as? ViewerReply.Done)?.data
            core.update { it.copy(children = it.children + (dir to DirEntry.parseAll(data)), rootError = if (dir == root) null else it.rootError) }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            if (dir == root) core.update { it.copy(rootError = error) }
        } finally {
            core.update { it.copy(busy = it.busy - dir) }
        }
    }

    private suspend fun loadStatus() {
        try {
            val status = ChangesStatus.parse(api.map("git.status", strFields("root" to root)))
            core.update { it.copy(marks = gitMarks(status, root)) }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            core.update { it.copy(marks = GitMarks()) }
        }
    }

    suspend fun refresh() {
        filesStale = true
        if (core.value.searching) files.reload()
        for (dir in listOf(root) + core.value.expanded.toList()) loadDir(dir)
        loadStatus()
    }

    fun pullRefresh() {
        viewModelScope.launch {
            core.update { it.copy(refreshing = true) }
            try {
                refresh()
            } finally {
                core.update { it.copy(refreshing = false) }
            }
        }
    }

    fun retryRoot() {
        viewModelScope.launch { loadDir(root) }
    }

    fun toggle(entry: DirEntry) {
        if (entry.path in core.value.expanded) {
            core.update { it.copy(expanded = it.expanded - entry.path) }
            return
        }
        val loaded = core.value.children.containsKey(entry.path)
        core.update { it.copy(expanded = it.expanded + entry.path) }
        if (!loaded) viewModelScope.launch { loadDir(entry.path) }
    }

    fun startSearch() {
        core.update { it.copy(searching = true) }
        if (filesStale) files.reload() else files.ensure()
    }

    fun stopSearch() {
        core.update { it.copy(searching = false, query = "") }
    }

    fun setQuery(query: String) {
        core.update { it.copy(query = query) }
    }

    public override fun onCleared() {
        api.unwatch("fs", root)
        api.unwatch("git", root)
        files.close()
    }
}

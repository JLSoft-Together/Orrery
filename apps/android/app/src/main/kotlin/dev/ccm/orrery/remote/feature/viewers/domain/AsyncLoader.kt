package dev.ccm.orrery.remote.feature.viewers.domain

import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.JsonObject
import kotlin.coroutines.cancellation.CancellationException

const val PANEL_TIMEOUT_MILLIS = 12_000L
const val PANEL_DEBOUNCE_MILLIS = 350L

data class AsyncState<out T : Any>(
    val data: T? = null,
    val has: Boolean = false,
    val error: Throwable? = null,
    val loading: Boolean = true,
)

class AsyncLoader<T : Any>(
    private val scope: CoroutineScope,
    private val load: suspend () -> T,
    events: Flow<JsonObject>? = null,
    private val reloadOn: (JsonObject) -> Boolean = { false },
    private val debounceMillis: Long = PANEL_DEBOUNCE_MILLIS,
    private val timeoutMillis: Long = PANEL_TIMEOUT_MILLIS,
    autoStart: Boolean = true,
) {
    private val flow = MutableStateFlow(AsyncState<T>(loading = autoStart))
    private var job: Job? = null
    private var debounce: Job? = null
    private var listener: Job? = null

    val state: StateFlow<AsyncState<T>> = flow.asStateFlow()

    init {
        listener = events?.filter(reloadOn)?.onEach {
            debounce?.cancel()
            debounce = scope.launch {
                delay(debounceMillis)
                reload()
            }
        }?.launchIn(scope)
        if (autoStart) reload()
    }

    fun ensure() {
        if (job == null) reload()
    }

    fun reload() {
        job?.cancel()
        flow.value = flow.value.copy(loading = true)
        job = scope.launch {
            try {
                val value = withTimeoutOrNull(timeoutMillis) { load() }
                flow.value = if (value == null) {
                    flow.value.copy(error = ViewerFailure("timeout"), loading = false)
                } else {
                    AsyncState(value, has = true, error = null, loading = false)
                }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                flow.value = flow.value.copy(error = error, loading = false)
            }
        }
    }

    fun close() {
        job?.cancel()
        debounce?.cancel()
        listener?.cancel()
    }
}

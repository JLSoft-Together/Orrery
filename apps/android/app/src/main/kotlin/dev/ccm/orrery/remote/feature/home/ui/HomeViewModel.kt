package dev.ccm.orrery.remote.feature.home.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.home.data.HomeSource
import dev.ccm.orrery.remote.remote.link.CALM_GRACE_MILLIS
import dev.ccm.orrery.remote.remote.link.CalmTracker
import dev.ccm.orrery.remote.feature.home.domain.HomeModel
import dev.ccm.orrery.remote.feature.home.domain.buildHomeModel
import java.time.ZoneId
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

sealed interface HomeUiState {
    data object Loading : HomeUiState

    data class Loaded(val model: HomeModel) : HomeUiState
}

class HomeViewModel(
    private val source: HomeSource,
    private val clock: AppClock,
    private val zone: ZoneId = ZoneId.systemDefault(),
    graceMillis: Long = CALM_GRACE_MILLIS,
    private val work: CoroutineDispatcher = Dispatchers.Default,
) : ViewModel() {
    private val calm = CalmTracker(graceMillis)
    private val loaded = MutableStateFlow(false)
    private val tick = MutableStateFlow(0)
    private var tickJob: Job? = null

    val state: StateFlow<HomeUiState> = combine(loaded, source.machines, source.facts, tick) { ready, machines, facts, _ ->
        if (!ready) HomeUiState.Loading else HomeUiState.Loaded(buildHomeModel(machines, facts, calm, clock.nowMillis(), zone))
    }
        .onEach { if (it is HomeUiState.Loaded) scheduleTick(it.model.deadlineMillis) }
        .flowOn(work)
        .stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), HomeUiState.Loading)

    init {
        viewModelScope.launch {
            quietly { source.load() }
            loaded.value = true
        }
    }

    private fun scheduleTick(deadline: Long?) {
        tickJob?.cancel()
        tickJob = null
        if (deadline == null) return
        tickJob = viewModelScope.launch {
            delay((deadline - clock.nowMillis()).coerceAtLeast(0L) + 1L)
            tick.value += 1
        }
    }

    fun open(id: String, then: () -> Unit) {
        viewModelScope.launch { quietly { source.open(id) } }
        then()
    }

    fun retryNow(id: String) = source.retryNow(id)

    fun reconnect(id: String) {
        viewModelScope.launch { quietly { source.reconnect(id) } }
    }

    fun rename(id: String, name: String) {
        viewModelScope.launch { quietly { source.rename(id, name) } }
    }

    fun forget(id: String) {
        viewModelScope.launch { quietly { source.forget(id) } }
    }

    fun forgetAll(ids: List<String>, done: () -> Unit) {
        viewModelScope.launch {
            ids.forEach { id -> quietly { source.forget(id) } }
            done()
        }
    }

    private suspend fun quietly(block: suspend () -> Unit) {
        try {
            block()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            return
        }
    }

    private companion object {
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}

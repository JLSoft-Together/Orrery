package dev.ccm.orrery.remote.feature.viewers.ui.run

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.domain.diff.AgentPane
import dev.ccm.orrery.remote.feature.viewers.domain.diff.agentPanes
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogBuffer
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogChunk
import dev.ccm.orrery.remote.feature.viewers.domain.run.RunLogLine
import dev.ccm.orrery.remote.feature.viewers.domain.run.crashExcerpt
import dev.ccm.orrery.remote.feature.viewers.domain.str
import dev.ccm.orrery.remote.feature.viewers.ui.viewerErrorText
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

const val RUN_LOG_DEBOUNCE_MILLIS = 250L
const val RUN_LOG_PULL_LOOPS = 12
val RunLogStreams = listOf(null, "build", "app", "logcat")

data class RunLogUi(
    val lines: List<RunLogLine> = emptyList(),
    val gap: Boolean = false,
    val hasCrash: Boolean = false,
    val stream: String? = null,
    val loading: Boolean = true,
    val error: Throwable? = null,
) {
    val visible: List<RunLogLine>
        get() = if (stream == null) lines else lines.filter { it.stream == stream }
}

class RunLogViewModel(
    val machineId: String,
    val sessionId: String,
    val cwd: String,
    source: ViewerSource,
    private val drafts: ChatDrafts,
    private val crashPrompt: () -> String,
) : ViewModel() {
    private val api = source.api(machineId)
    private val buffer = RunLogBuffer()
    private val state = MutableStateFlow(RunLogUi())
    private val view = MutableStateFlow(MachineView())
    private val pickFlow = MutableStateFlow<List<AgentPane>?>(null)
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private val openFlow = MutableSharedFlow<String>(extraBufferCapacity = 4)
    private var debounce: Job? = null
    private var pulling = false
    private var again = false

    private val watchRoot: String
        get() = cwd.ifEmpty { "-" }

    val ui: StateFlow<RunLogUi> = state.asStateFlow()

    val pick: StateFlow<List<AgentPane>?> = pickFlow.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val opens: SharedFlow<String> = openFlow.asSharedFlow()

    init {
        api.watch("run", watchRoot)
        api.events.onEach(::onEvent).launchIn(viewModelScope)
        source.view(machineId).onEach { view.value = it }.launchIn(viewModelScope)
        pull(first = true)
    }

    private fun onEvent(event: JsonObject) {
        when (event["t"].str()) {
            "hello" -> schedule()
            "run.event" -> {
                val body = event["event"] as? JsonObject ?: return
                if (body["type"].str() == "log" && body["sessionId"].str() == sessionId) schedule()
            }
        }
    }

    private fun schedule() {
        debounce?.cancel()
        debounce = viewModelScope.launch {
            delay(RUN_LOG_DEBOUNCE_MILLIS)
            pullNow(first = false)
        }
    }

    fun retry() = pull(first = true)

    fun pickStream(stream: String?) = state.update { it.copy(stream = stream) }

    private fun pull(first: Boolean) {
        viewModelScope.launch { pullNow(first) }
    }

    private suspend fun pullNow(first: Boolean) {
        if (pulling) {
            again = true
            return
        }
        pulling = true
        try {
            var fresh = first || buffer.last == 0
            for (i in 0 until RUN_LOG_PULL_LOOPS) {
                val fields = buildJsonObject {
                    put("session", sessionId)
                    if (!fresh) put("since", JsonPrimitive(buffer.last))
                }
                val reply = api.call("run.log", fields)
                val chunk = RunLogChunk.parse((reply as? ViewerReply.Done)?.data)
                buffer.add(chunk, first = fresh)
                publish(error = null, loading = false)
                fresh = false
                if (!chunk.more) break
            }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            state.update { it.copy(error = error, loading = false) }
        } finally {
            pulling = false
        }
        if (again) {
            again = false
            pullNow(first = false)
        }
    }

    private fun publish(error: Throwable?, loading: Boolean) {
        state.update { it.copy(lines = buffer.lines, gap = buffer.gap, hasCrash = buffer.hasCrash, error = error, loading = loading) }
    }

    fun errorText(error: Throwable): UiText =
        if ((error as? ViewerFailure)?.code == "denied") UiText.Res(R.string.run_log_unsupported) else viewerErrorText(error)

    fun sendCrash() {
        val crash = crashExcerpt(buffer.lines) ?: return
        val panes = agentPanes(view.value.tabs, cwd)
        when {
            panes.isEmpty() -> toast(UiText.Res(R.string.run_log_no_agent))
            panes.size == 1 -> deliver(panes.first(), crash)
            else -> pickFlow.value = panes
        }
    }

    fun pickPane(paneKey: String) {
        val chosen = pickFlow.value?.firstOrNull { it.key == paneKey } ?: return
        val crash = crashExcerpt(buffer.lines) ?: return
        pickFlow.value = null
        deliver(chosen, crash)
    }

    fun dismissPick() {
        pickFlow.value = null
    }

    private fun deliver(pane: AgentPane, crash: String) {
        drafts.put(machineId, pane.key, "${crashPrompt()}\n\n```\n$crash\n```")
        toast(UiText.Res(R.string.run_log_crash_filled))
        openFlow.tryEmit(pane.key)
    }

    private fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }

    public override fun onCleared() {
        debounce?.cancel()
        api.unwatch("run", watchRoot)
    }
}

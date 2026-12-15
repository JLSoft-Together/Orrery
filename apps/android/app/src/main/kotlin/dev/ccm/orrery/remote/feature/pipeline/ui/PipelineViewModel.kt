package dev.ccm.orrery.remote.feature.pipeline.ui

import androidx.compose.runtime.Immutable
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.pipeline.data.PipelineFeed
import dev.ccm.orrery.remote.feature.pipeline.data.PipelineSource
import dev.ccm.orrery.remote.feature.pipeline.domain.PaneRef
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineCard
import dev.ccm.orrery.remote.feature.pipeline.domain.PipelineData
import dev.ccm.orrery.remote.feature.pipeline.domain.findPane
import dev.ccm.orrery.remote.feature.pipeline.domain.mergeFields
import dev.ccm.orrery.remote.feature.pipeline.domain.pipelineFromReply
import dev.ccm.orrery.remote.remote.command.CommandResult
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.commandMessage
import dev.ccm.orrery.remote.remote.command.errorMessage
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

@Immutable
sealed interface PipelineBody {
    data object Loading : PipelineBody

    data class Error(val message: UiText) : PipelineBody

    data class Content(val data: PipelineData) : PipelineBody
}

@Immutable
data class PipelineUi(
    val body: PipelineBody = PipelineBody.Loading,
    val full: Boolean = true,
    val merging: Set<String> = emptySet(),
    val chatEnabled: Boolean = false,
    val refreshing: Boolean = false,
)

class PipelineViewModel(
    val machineId: String,
    private val source: PipelineSource,
    private val refreshMillis: Long = REFRESH_MILLIS,
) : ViewModel() {
    private val uiFlow = MutableStateFlow(PipelineUi())
    private var feed = PipelineFeed()
    private var generation = 0
    private val commands = source.commands(machineId)

    val runner = CommandRunner(viewModelScope, commands, { feed.machineName.ifEmpty { null } }, { feed.view.role })

    val ui: StateFlow<PipelineUi> = uiFlow

    init {
        source.feed(machineId).onEach(::apply).launchIn(viewModelScope)
        load()
    }

    private fun apply(next: PipelineFeed) {
        feed = next
        uiFlow.update { it.copy(full = next.view.role.canFull, chatEnabled = next.view.chatEnabled) }
    }

    fun load() {
        val mine = ++generation
        uiFlow.update { if (it.body is PipelineBody.Content) it else it.copy(body = PipelineBody.Loading) }
        viewModelScope.launch {
            val body = when (val result = source.fetchPipeline(machineId)) {
                is CommandResult.Ok -> pipelineFromReply(result.reply)?.let { PipelineBody.Content(it) } ?: PipelineBody.Error(errorMessage("invalid"))
                is CommandResult.Failed -> PipelineBody.Error(commandMessage(result.error, feed.machineName.ifEmpty { null }))
            }
            if (mine != generation) return@launch
            uiFlow.update { if (body is PipelineBody.Error && it.body is PipelineBody.Content) it else it.copy(body = body) }
        }
    }

    fun refresh() {
        if (uiFlow.value.refreshing) return
        uiFlow.update { it.copy(refreshing = true) }
        load()
        viewModelScope.launch {
            delay(refreshMillis)
            uiFlow.update { it.copy(refreshing = false) }
        }
    }

    fun open(card: PipelineCard, go: (PaneRef, Boolean) -> Unit) {
        val key = card.pane ?: return
        val pane = findPane(feed.view.workspace, key)
        if (pane == null) {
            runner.toast(UiText.Res(R.string.pip_pane_gone))
            return
        }
        go(pane, uiFlow.value.chatEnabled)
    }

    fun merge(card: PipelineCard) {
        val n = card.mergeN ?: return
        val pane = card.mergePane ?: return
        if (card.id in uiFlow.value.merging) return
        if (!runner.requireFull()) return
        uiFlow.update { it.copy(merging = it.merging + card.id) }
        viewModelScope.launch {
            try {
                runner.run("ws.merge", mergeFields(pane, n), UiText.Res(R.string.pip_merge_filled))
            } finally {
                uiFlow.update { it.copy(merging = it.merging - card.id) }
            }
        }
    }

    private companion object {
        const val REFRESH_MILLIS = 600L
    }
}

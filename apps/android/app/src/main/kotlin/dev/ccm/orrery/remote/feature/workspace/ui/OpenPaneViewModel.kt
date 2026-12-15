package dev.ccm.orrery.remote.feature.workspace.ui

import androidx.compose.runtime.Immutable
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.workspace.data.WorkspaceSource
import dev.ccm.orrery.remote.feature.workspace.domain.OpenPaneForm
import dev.ccm.orrery.remote.feature.workspace.domain.PROMPT_MAX
import dev.ccm.orrery.remote.feature.workspace.domain.ProjectChoice
import dev.ccm.orrery.remote.feature.workspace.domain.WorkspaceModel
import dev.ccm.orrery.remote.feature.workspace.domain.projectChoices
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

@Immutable
data class OpenPaneUi(
    val form: OpenPaneForm = OpenPaneForm(),
    val choices: List<ProjectChoice> = emptyList(),
    val online: Boolean = false,
    val role: DeviceRole = DeviceRole.Full,
    val machineName: String = "",
) {
    val canOpen: Boolean get() = form.canOpen(online, role.canFull)
}

class OpenPaneViewModel(machineId: String, source: WorkspaceSource) : ViewModel() {
    private val form = MutableStateFlow(OpenPaneForm())
    private val closedFlow = MutableSharedFlow<Unit>(extraBufferCapacity = 1)

    @Volatile
    private var latest = OpenPaneUi()

    val runner = CommandRunner(viewModelScope, source.commands(machineId), { latest.machineName.ifEmpty { null } }, { latest.role })

    val closed: SharedFlow<Unit> = closedFlow.asSharedFlow()

    val ui: StateFlow<OpenPaneUi> = combine(source.feed(machineId), form) { feed, f ->
        val view = feed.view
        OpenPaneUi(
            form = f,
            choices = projectChoices(view.snapshot, WorkspaceModel.parse(view.workspace)),
            online = feed.link.isReady,
            role = view.role,
            machineName = feed.machineName,
        ).also { latest = it }
    }.stateIn(viewModelScope, SharingStarted.WhileSubscribed(STOP_TIMEOUT_MILLIS), OpenPaneUi())

    fun pickDir(dir: String) = form.update { it.copy(dir = dir) }

    fun pickPreset(preset: String) = form.update { it.copy(preset = preset) }

    fun setPrompt(text: String) = form.update { it.copy(prompt = text.take(PROMPT_MAX), submit = it.submit && text.trim().isNotEmpty()) }

    fun setSubmit(value: Boolean) = form.update { it.copy(submit = value && it.canSubmitToggle) }

    fun open() {
        val current = form.value
        val fields = current.fields() ?: return
        if (current.busy) return
        form.update { it.copy(busy = true) }
        viewModelScope.launch {
            val reply = runner.run("ws.open", fields, success = UiText.Res(R.string.pane_opened))
            if (reply != null) closedFlow.emit(Unit) else form.update { it.copy(busy = false) }
        }
    }

    private fun MutableStateFlow<OpenPaneForm>.update(block: (OpenPaneForm) -> OpenPaneForm) {
        value = block(value)
    }

    private companion object {
        const val STOP_TIMEOUT_MILLIS = 5_000L
    }
}

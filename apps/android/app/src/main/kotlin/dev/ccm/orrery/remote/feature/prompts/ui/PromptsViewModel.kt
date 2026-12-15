package dev.ccm.orrery.remote.feature.prompts.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.prompts.data.PromptCall
import dev.ccm.orrery.remote.feature.prompts.data.PromptsApi
import dev.ccm.orrery.remote.feature.prompts.data.PromptsFeed
import dev.ccm.orrery.remote.feature.prompts.data.PromptsSource
import dev.ccm.orrery.remote.feature.prompts.domain.PROMPTS_CAP
import dev.ccm.orrery.remote.feature.prompts.domain.PromptDraft
import dev.ccm.orrery.remote.feature.prompts.domain.PromptList
import dev.ccm.orrery.remote.feature.prompts.domain.draftError
import dev.ccm.orrery.remote.feature.prompts.domain.promptFailureText
import dev.ccm.orrery.remote.feature.prompts.domain.PromptFailure
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonPrimitive

enum class PromptsStatus { Loading, Ready, Failed }

data class PromptsUi(
    val available: Boolean = false,
    val status: PromptsStatus = PromptsStatus.Loading,
    val list: PromptList = PromptList(),
    val canWrite: Boolean = false,
)

class PromptsViewModel(
    val machineId: String,
    private val paneKey: String,
    source: PromptsSource,
) : ViewModel() {
    private val commands = source.commands(machineId)
    private val api = PromptsApi(commands)
    private val state = MutableStateFlow(PromptsUi())
    private var feed = PromptsFeed("", LinkState(), MachineView())
    private var generation = 0

    val ui: StateFlow<PromptsUi> = state

    val runner = CommandRunner(viewModelScope, commands, { feed.machineName.ifEmpty { null } }, { feed.view.role })

    init {
        viewModelScope.launch {
            source.feed(machineId).collect { next ->
                val wasAvailable = state.value.available
                feed = next
                val available = next.view.hasCap(PROMPTS_CAP)
                state.update { it.copy(available = available, canWrite = roleAllows(next.view.role, RoleNeed.Full)) }
                if (available && !wasAvailable) load()
            }
        }
        viewModelScope.launch {
            source.events(machineId).collect { event ->
                val type = (event["t"] as? JsonPrimitive)?.content
                if ((type == "prompts" || type == "hello") && state.value.available) load()
            }
        }
    }

    fun load() {
        val gen = ++generation
        viewModelScope.launch {
            val call = api.list(paneKey)
            if (gen != generation) return@launch
            when (call) {
                is PromptCall.Done -> state.update { it.copy(list = call.value, status = PromptsStatus.Ready) }
                is PromptCall.Failed -> state.update { it.copy(status = PromptsStatus.Failed) }
            }
        }
    }

    fun requireWrite(): Boolean = runner.requireFull()

    suspend fun save(draft: PromptDraft): UiText? {
        val invalid = draftError(draft)
        if (invalid != null) return promptFailureText(PromptFailure(invalid), null)
        if (!roleAllows(feed.view.role, RoleNeed.Full)) return roleNeedMessage(RoleNeed.Full)
        return when (val call = api.save(draft)) {
            is PromptCall.Done -> {
                load()
                runner.toast(UiText.Res(R.string.prompts_saved))
                null
            }
            is PromptCall.Failed -> promptFailureText(call.failure, feed.machineName.ifEmpty { null })
        }
    }

    fun delete(id: String) {
        if (!runner.requireFull()) return
        viewModelScope.launch {
            when (val call = api.delete(id)) {
                is PromptCall.Done -> {
                    load()
                    runner.toast(UiText.Res(R.string.prompts_deleted))
                }
                is PromptCall.Failed -> runner.toast(promptFailureText(call.failure, feed.machineName.ifEmpty { null }))
            }
        }
    }
}

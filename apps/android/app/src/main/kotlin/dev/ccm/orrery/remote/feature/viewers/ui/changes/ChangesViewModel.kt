package dev.ccm.orrery.remote.feature.viewers.ui.changes

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.ChangeEntry
import dev.ccm.orrery.remote.feature.viewers.domain.ChangesStatus
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.git.canCommit
import dev.ccm.orrery.remote.feature.viewers.domain.strFields
import dev.ccm.orrery.remote.feature.viewers.ui.git.GitActionsHost
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put

fun diffOrder(status: ChangesStatus): List<ChangeEntry> {
    val seen = HashSet<String>()
    return (status.staged + status.unstaged).filter { seen.add(it.path) }
}

data class CommitUi(val message: String = "", val committing: Boolean = false)

class ChangesViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
) : ViewModel() {
    private val api = source.api(machineId)
    private val host = GitActionsHost(source, machineId, viewModelScope)
    private val loader = AsyncLoader(
        scope = viewModelScope,
        load = { ChangesStatus.parse(api.map("git.status", strFields("root" to root))) },
        events = api.events,
        reloadOn = { event -> changedUnder(event, "git.changed", root) },
    )
    private val commitFlow = MutableStateFlow(CommitUi())
    private val discardFlow = MutableStateFlow<ChangeEntry?>(null)

    val state: StateFlow<AsyncState<ChangesStatus>> = loader.state

    val commitUi: StateFlow<CommitUi> = commitFlow.asStateFlow()

    val pendingDiscard: StateFlow<ChangeEntry?> = discardFlow.asStateFlow()

    val role: StateFlow<DeviceRole> = host.role

    val toasts: SharedFlow<ToastMessage> = host.toasts

    init {
        api.watch("git", root)
    }

    fun reload() = loader.reload()

    fun setMessage(text: String) = commitFlow.update { it.copy(message = text) }

    fun stage(paths: List<String>) = pathsAction("git.stage", paths)

    fun unstage(paths: List<String>) = pathsAction("git.unstage", paths)

    fun askDiscard(entry: ChangeEntry) {
        if (host.actions.allowed(RoleNeed.Full)) discardFlow.value = entry
    }

    fun cancelDiscard() {
        discardFlow.value = null
    }

    fun confirmDiscard() {
        val entry = discardFlow.value ?: return
        discardFlow.value = null
        viewModelScope.launch {
            host.actions.run("git.discard", strFields("root" to root, "path" to entry.path), need = RoleNeed.Full, after = ::reload)
        }
    }

    fun commit() {
        val staged = state.value.data?.staged.orEmpty()
        val current = commitFlow.value
        if (current.committing || !canCommit(staged, current.message)) return
        if (!host.actions.allowed(RoleNeed.Full)) return
        commitFlow.update { it.copy(committing = true) }
        viewModelScope.launch {
            val fields = strFields("root" to root, "message" to current.message.trim())
            host.actions.run(
                "git.commit",
                fields,
                success = UiText.Res(R.string.v_committed),
                need = RoleNeed.Full,
                after = {
                    commitFlow.update { if (it.message == current.message) it.copy(message = "") else it }
                    reload()
                },
            )
            commitFlow.update { it.copy(committing = false) }
        }
    }

    private fun pathsAction(type: String, paths: List<String>) {
        if (paths.isEmpty()) return
        val fields: JsonObject = buildJsonObject {
            put("root", root)
            put("paths", JsonArray(paths.map { JsonPrimitive(it) }))
        }
        viewModelScope.launch { host.actions.run(type, fields, need = RoleNeed.Full, after = ::reload) }
    }

    override fun onCleared() {
        api.unwatch("git", root)
        loader.close()
    }
}

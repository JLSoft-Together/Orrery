package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncLoader
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.SLOW_COMMAND_MILLIS
import dev.ccm.orrery.remote.feature.viewers.domain.changedUnder
import dev.ccm.orrery.remote.feature.viewers.domain.git.LocalRef
import dev.ccm.orrery.remote.feature.viewers.domain.git.PushPreview
import dev.ccm.orrery.remote.feature.viewers.domain.git.RefsInfo
import dev.ccm.orrery.remote.feature.viewers.domain.git.branchCreateFields
import dev.ccm.orrery.remote.feature.viewers.domain.git.pushFields
import dev.ccm.orrery.remote.feature.viewers.domain.strFields
import dev.ccm.orrery.remote.feature.viewers.ui.viewerErrorText
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class PushRequest(val ref: LocalRef, val preview: PushPreview)

data class BranchDialogs(
    val creating: Boolean = false,
    val push: PushRequest? = null,
    val delete: LocalRef? = null,
    val fetching: Boolean = false,
    val previewing: Boolean = false,
)

class BranchesViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
) : ViewModel() {
    private val api = source.api(machineId)
    private val host = GitActionsHost(source, machineId, viewModelScope)
    private val dialogs = MutableStateFlow(BranchDialogs())
    private val loader = AsyncLoader(
        scope = viewModelScope,
        load = { RefsInfo.parse(api.map("log.refs", strFields("root" to root))) },
        events = api.events,
        reloadOn = { changedUnder(it, "git.changed", root) },
    )

    val state: StateFlow<AsyncState<RefsInfo>> = loader.state

    val dialog: StateFlow<BranchDialogs> = dialogs.asStateFlow()

    val role: StateFlow<DeviceRole> = host.role

    val toasts: SharedFlow<ToastMessage> = host.toasts

    init {
        api.watch("git", root)
    }

    fun reload() = loader.reload()

    fun fetch() {
        if (dialogs.value.fetching || !host.actions.allowed(RoleNeed.Full)) return
        dialogs.update { it.copy(fetching = true) }
        viewModelScope.launch {
            host.actions.run(
                "branch.fetch",
                strFields("root" to root),
                SLOW_COMMAND_MILLIS,
                UiText.Res(R.string.v_fetched),
                RoleNeed.Full,
                ::reload,
            )
            dialogs.update { it.copy(fetching = false) }
        }
    }

    fun askCreate() {
        if (host.actions.allowed(RoleNeed.Full)) dialogs.update { it.copy(creating = true) }
    }

    fun create(name: String) {
        dialogs.update { it.copy(creating = false) }
        val trimmed = name.trim()
        if (trimmed.isEmpty()) return
        val head = state.value.data?.head
        viewModelScope.launch {
            host.actions.run(
                "branch.create",
                branchCreateFields(root, trimmed, head),
                success = UiText.Res(R.string.v_branch_created, listOf(trimmed)),
                need = RoleNeed.Full,
                after = ::reload,
            )
        }
    }

    fun askPush(ref: LocalRef) {
        if (dialogs.value.previewing || !host.actions.allowed(RoleNeed.Full)) return
        dialogs.update { it.copy(previewing = true) }
        viewModelScope.launch {
            try {
                val preview = PushPreview.parse(api.map("branch.push-preview", strFields("root" to root, "ref" to ref.ref)))
                dialogs.update { it.copy(push = PushRequest(ref, preview)) }
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                host.toast(viewerErrorText(error))
            } finally {
                dialogs.update { it.copy(previewing = false) }
            }
        }
    }

    fun cancelPush() = dialogs.update { it.copy(push = null) }

    fun confirmPush() {
        val request = dialogs.value.push ?: return
        dialogs.update { it.copy(push = null) }
        viewModelScope.launch {
            host.actions.run(
                "branch.push",
                pushFields(request.preview, root, request.ref.ref),
                SLOW_COMMAND_MILLIS,
                UiText.Res(R.string.v_pushed),
                RoleNeed.Full,
                ::reload,
            )
        }
    }

    fun askDelete(ref: LocalRef) {
        if (host.actions.allowed(RoleNeed.Full)) dialogs.update { it.copy(delete = ref) }
    }

    fun cancelDelete() = dialogs.update { it.copy(delete = null) }

    fun confirmDelete() {
        val ref = dialogs.value.delete ?: return
        dialogs.update { it.copy(delete = null) }
        viewModelScope.launch {
            host.actions.run(
                "branch.delete",
                strFields("root" to root, "ref" to ref.ref),
                SLOW_COMMAND_MILLIS,
                UiText.Res(R.string.v_branch_deleted),
                RoleNeed.Full,
                ::reload,
            )
        }
    }

    fun dismissCreate() = dialogs.update { it.copy(creating = false) }

    fun update(ref: LocalRef) {
        viewModelScope.launch {
            host.actions.run(
                "branch.update",
                strFields("root" to root, "ref" to ref.ref),
                SLOW_COMMAND_MILLIS,
                UiText.Res(R.string.v_updated),
                RoleNeed.Full,
                ::reload,
            )
        }
    }

    override fun onCleared() {
        api.unwatch("git", root)
        loader.close()
    }
}

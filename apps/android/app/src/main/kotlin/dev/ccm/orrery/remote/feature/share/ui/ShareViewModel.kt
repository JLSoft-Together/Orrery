package dev.ccm.orrery.remote.feature.share.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.media.api.MediaUpload
import dev.ccm.orrery.remote.feature.media.api.UploadOutcome
import dev.ccm.orrery.remote.feature.share.api.ShareInbox
import dev.ccm.orrery.remote.feature.share.data.ShareMachine
import dev.ccm.orrery.remote.feature.share.data.ShareSource
import dev.ccm.orrery.remote.feature.share.domain.SharePane
import dev.ccm.orrery.remote.feature.share.domain.SharePlan
import dev.ccm.orrery.remote.feature.share.domain.ShareIssue
import dev.ccm.orrery.remote.feature.share.domain.ShareKind
import dev.ccm.orrery.remote.feature.share.domain.ShareParse
import dev.ccm.orrery.remote.feature.share.domain.SharedContent
import dev.ccm.orrery.remote.feature.share.domain.planShare
import dev.ccm.orrery.remote.feature.share.domain.quoteSharedPath
import dev.ccm.orrery.remote.feature.share.domain.sharePanes
import dev.ccm.orrery.remote.remote.command.ToastMessage
import kotlin.coroutines.cancellation.CancellationException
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

data class ShareOpen(val machineId: String, val paneKey: String)

data class ShareUi(
    val content: SharedContent? = null,
    val issue: ShareIssue? = null,
    val machines: List<ShareMachine> = emptyList(),
    val machineId: String? = null,
    val paneKey: String? = null,
    val dropSecrets: Boolean = true,
    val busy: Boolean = false,
) {
    val plan: SharePlan?
        get() = content?.let { planShare(it, dropSecrets) }

    val machine: ShareMachine?
        get() = machines.firstOrNull { it.id == machineId }

    val panes: List<SharePane>
        get() = machine?.let { sharePanes(it.view.tabs, it.view.chatEnabled) }.orEmpty()

    val chosen: SharePane?
        get() = panes.firstOrNull { it.key == paneKey }
}

class ShareViewModel(
    private val token: Long,
    private val inbox: ShareInbox,
    private val source: ShareSource,
    private val upload: MediaUpload,
    private val drafts: ChatDrafts,
) : ViewModel() {
    private val state = MutableStateFlow(ShareUi())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private val openFlow = MutableSharedFlow<ShareOpen>(extraBufferCapacity = 2)
    private var previousLive: Set<String>? = null
    private var inserted = false

    val ui: StateFlow<ShareUi> = state.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val opens: SharedFlow<ShareOpen> = openFlow.asSharedFlow()

    init {
        when (val parse = inbox.parseOf(token)) {
            is ShareParse.Ok -> state.update { it.copy(content = parse.content) }
            is ShareParse.Fail -> state.update { it.copy(issue = parse.issue) }
            null -> state.update { it.copy(issue = ShareIssue.Empty) }
        }
        source.machines.onEach { list ->
            if (previousLive == null && list.isNotEmpty()) previousLive = source.connect(list.map { it.id }.toSet())
            state.update { it.copy(machines = list) }
        }.launchIn(viewModelScope)
    }

    fun setDropSecrets(value: Boolean) = state.update { it.copy(dropSecrets = value) }

    fun pickMachine(id: String) {
        source.focus(id)
        state.update { it.copy(machineId = id, paneKey = null) }
    }

    fun pickPane(key: String) = state.update { it.copy(paneKey = key) }

    fun insert() {
        val current = state.value
        val content = current.content ?: return
        val machine = current.machine ?: return
        val pane = current.chosen ?: return
        if (current.busy) return
        if (content.kind == ShareKind.Image && (!upload.supports(machine.view) || pane.root == null)) {
            toast(UiText.Res(R.string.share_no_upload))
            return
        }
        state.update { it.copy(busy = true) }
        viewModelScope.launch {
            try {
                val text = textFor(content, machine, pane) ?: return@launch
                drafts.put(machine.id, pane.key, text)
                inserted = true
                toast(UiText.Res(R.string.share_inserted))
                openFlow.tryEmit(ShareOpen(machine.id, pane.key))
            } catch (error: CancellationException) {
                throw error
            } finally {
                state.update { it.copy(busy = false) }
            }
        }
    }

    private suspend fun textFor(content: SharedContent, machine: ShareMachine, pane: SharePane): String? {
        if (content.kind != ShareKind.Image) return planShare(content, state.value.dropSecrets).text
        return when (val out = upload.upload(machine.id, pane.root.orEmpty(), content.bytes ?: ByteArray(0))) {
            is UploadOutcome.Done -> quoteSharedPath(out.path)
            is UploadOutcome.Failed -> {
                toast(out.message)
                null
            }
        }
    }

    private fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }

    public override fun onCleared() {
        inbox.release(token)
        val previous = previousLive
        if (previous != null && !inserted) source.restore(previous)
    }
}

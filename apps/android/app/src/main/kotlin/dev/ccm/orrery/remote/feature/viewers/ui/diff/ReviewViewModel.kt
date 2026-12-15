package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ReviewBoard
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.diff.AgentPane
import dev.ccm.orrery.remote.feature.viewers.domain.diff.LineRef
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewComment
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewDraft
import dev.ccm.orrery.remote.feature.viewers.domain.diff.ReviewSendStep
import dev.ccm.orrery.remote.feature.viewers.domain.diff.agentPanes
import dev.ccm.orrery.remote.feature.viewers.domain.diff.buildReviewPrompt
import dev.ccm.orrery.remote.feature.viewers.domain.diff.reviewSendStep
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.onEach

class ReviewViewModel(
    val machineId: String,
    val root: String,
    source: ViewerSource,
    private val board: ReviewBoard,
    private val drafts: ChatDrafts,
    private val resolve: (UiText) -> String,
) : ViewModel() {
    private val view = MutableStateFlow(MachineView())
    private val pickFlow = MutableStateFlow<List<AgentPane>?>(null)
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private val openFlow = MutableSharedFlow<String>(extraBufferCapacity = 4)

    val draft: StateFlow<ReviewDraft> = board.draft

    val pick: StateFlow<List<AgentPane>?> = pickFlow.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val opens: SharedFlow<String> = openFlow.asSharedFlow()

    init {
        source.view(machineId).onEach { view.value = it }.launchIn(viewModelScope)
    }

    fun put(comment: ReviewComment) = board.put(comment)

    fun remove(path: String, ref: LineRef) = board.remove(path, ref)

    fun toggleReviewed(path: String) = board.toggleReviewed(path)

    fun dismissPick() {
        pickFlow.value = null
    }

    fun send() {
        val current = view.value
        val panes = agentPanes(current.tabs, root)
        when (val step = reviewSendStep(draft.value.count, current.role, panes)) {
            ReviewSendStep.Empty -> Unit
            is ReviewSendStep.Denied -> toast(roleNeedMessage(step.need))
            ReviewSendStep.NoAgent -> toast(UiText.Res(R.string.run_log_no_agent))
            is ReviewSendStep.Pick -> pickFlow.value = step.panes
            is ReviewSendStep.Deliver -> deliver(step.pane)
        }
    }

    fun pickPane(paneKey: String) {
        val chosen = pickFlow.value?.firstOrNull { it.key == paneKey } ?: return
        pickFlow.value = null
        deliver(chosen)
    }

    private fun deliver(pane: AgentPane) {
        if (!view.value.chatEnabled) {
            toast(UiText.Res(R.string.review_no_chat))
            return
        }
        val prompt = buildReviewPrompt(draft.value.comments.values, resolve(UiText.Res(R.string.review_prompt_head)))
        drafts.put(machineId, pane.key, prompt.text)
        board.clearSent(prompt.included)
        val notSent = UiText.Res(R.string.review_not_sent)
        toast(if (prompt.left > 0) UiText.Res(R.string.review_sent_left, listOf(notSent, UiText.Res(R.string.review_left, listOf(prompt.left)))) else notSent)
        openFlow.tryEmit(pane.key)
    }

    private fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }
}

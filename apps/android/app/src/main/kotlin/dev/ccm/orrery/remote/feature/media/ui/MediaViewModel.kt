package dev.ccm.orrery.remote.feature.media.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.media.data.MachineDeskCall
import dev.ccm.orrery.remote.feature.media.data.MediaFeed
import dev.ccm.orrery.remote.feature.media.data.MediaSource
import dev.ccm.orrery.remote.feature.media.domain.DeskFailure
import dev.ccm.orrery.remote.feature.media.domain.IgnoreResult
import dev.ccm.orrery.remote.feature.media.domain.ImageIo
import dev.ccm.orrery.remote.feature.media.domain.MediaError
import dev.ccm.orrery.remote.feature.media.domain.MediaFailure
import dev.ccm.orrery.remote.feature.media.domain.MediaFlow
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.media.domain.PUT_CAP
import dev.ccm.orrery.remote.feature.media.domain.deskFailureText
import dev.ccm.orrery.remote.feature.media.domain.mediaErrorText
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

data class MediaUi(
    val available: Boolean = false,
    val busy: Boolean = false,
    val offerRoot: String? = null,
)

class MediaViewModel(
    val machineId: String,
    source: MediaSource,
    private val io: ImageIo,
    prefs: MediaPrefs,
) : ViewModel() {
    private val commands = source.commands(machineId)
    private val flow = MediaFlow(MachineDeskCall(commands), prefs, io.shrink)
    private val state = MutableStateFlow(MediaUi())
    private val pathFlow = MutableSharedFlow<String>(extraBufferCapacity = 4)
    private var feed = MediaFeed("", LinkState(), MachineView())

    val ui: StateFlow<MediaUi> = state

    val paths: SharedFlow<String> = pathFlow.asSharedFlow()

    val runner = CommandRunner(viewModelScope, commands, { feed.machineName.ifEmpty { null } }, { feed.view.role })

    init {
        viewModelScope.launch {
            source.feed(machineId).collect { next ->
                feed = next
                state.update { it.copy(available = next.view.hasCap(PUT_CAP) && next.view.role.canFull) }
            }
        }
    }

    fun send(root: String, uri: String?) {
        if (uri == null) return
        if (!runner.requireFull()) {
            viewModelScope.launch { io.discard(uri) }
            return
        }
        viewModelScope.launch {
            state.update { it.copy(busy = true) }
            try {
                val result = flow.sendImage(root) { io.read(uri) }
                if (result != null) {
                    pathFlow.emit(result.path)
                    runner.toast(UiText.Res(R.string.media_sent))
                    if (flow.shouldOfferIgnore(root)) state.update { it.copy(offerRoot = root) }
                }
            } catch (error: MediaFailure) {
                runner.toast(mediaErrorText(error.error))
            } finally {
                state.update { it.copy(busy = false) }
                io.discard(uri)
            }
        }
    }

    fun discard(uri: String) {
        viewModelScope.launch { io.discard(uri) }
    }

    fun cameraDenied() = runner.toast(mediaErrorText(MediaError.CameraDenied))

    fun declineIgnore() {
        val root = state.value.offerRoot ?: return
        state.update { it.copy(offerRoot = null) }
        viewModelScope.launch { flow.declineIgnore(root) }
    }

    fun acceptIgnore() {
        val root = state.value.offerRoot ?: return
        state.update { it.copy(offerRoot = null) }
        viewModelScope.launch {
            try {
                runner.toast(
                    UiText.Res(
                        when (flow.acceptIgnore(root)) {
                            IgnoreResult.Added -> R.string.media_ignore_done
                            IgnoreResult.Already -> R.string.media_ignore_already
                            IgnoreResult.Waiting -> R.string.v_wait_confirm
                        },
                    ),
                )
            } catch (error: DeskFailure) {
                runner.toast(deskFailureText(error))
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                runner.toast(UiText.Res(R.string.err_internal))
            }
        }
    }
}

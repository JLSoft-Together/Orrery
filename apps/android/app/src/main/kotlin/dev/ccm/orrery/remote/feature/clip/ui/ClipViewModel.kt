package dev.ccm.orrery.remote.feature.clip.ui

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.clip.data.ClipSource
import dev.ccm.orrery.remote.feature.clip.domain.CLIP_CAP
import dev.ccm.orrery.remote.feature.clip.domain.Clipboard
import dev.ccm.orrery.remote.feature.clip.domain.clipEventText
import dev.ccm.orrery.remote.feature.clip.domain.clipResultText
import dev.ccm.orrery.remote.feature.clip.domain.pushClip
import dev.ccm.orrery.remote.remote.command.CommandRunner
import dev.ccm.orrery.remote.remote.store.MachineView
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch

data class ClipUi(val available: Boolean = false)

class ClipViewModel(
    val machineId: String,
    private val source: ClipSource,
    private val clipboard: Clipboard,
) : ViewModel() {
    private val commands = source.commands(machineId)
    private val state = MutableStateFlow(ClipUi())
    private var view = MachineView()

    val ui: StateFlow<ClipUi> = state

    val runner = CommandRunner(viewModelScope, commands, { null }, { view.role })

    init {
        viewModelScope.launch {
            source.view(machineId).collect { next ->
                view = next
                state.value = ClipUi(available = next.hasCap(CLIP_CAP))
            }
        }
    }

    fun send() {
        if (!runner.requireFull()) return
        viewModelScope.launch {
            val text = try {
                clipboard.read()
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                null
            }
            runner.toast(clipResultText(pushClip(commands, text)))
        }
    }

    suspend fun listen() {
        source.events(machineId).collect { event ->
            val text = clipEventText(event) ?: return@collect
            try {
                clipboard.write(text)
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                return@collect
            }
            runner.toast(UiText.Res(R.string.clip_received))
        }
    }
}

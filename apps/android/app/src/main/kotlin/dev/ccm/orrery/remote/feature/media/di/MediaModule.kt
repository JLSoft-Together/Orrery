package dev.ccm.orrery.remote.feature.media.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.media.api.MediaEntry
import dev.ccm.orrery.remote.feature.media.api.MediaUpload
import dev.ccm.orrery.remote.feature.media.api.UploadOutcome
import dev.ccm.orrery.remote.feature.media.data.MachineDeskCall
import dev.ccm.orrery.remote.feature.media.domain.MediaError
import dev.ccm.orrery.remote.feature.media.domain.MediaFailure
import dev.ccm.orrery.remote.feature.media.domain.MediaFlow
import dev.ccm.orrery.remote.feature.media.domain.PUT_CAP
import dev.ccm.orrery.remote.feature.media.domain.mediaErrorText
import dev.ccm.orrery.remote.remote.store.MachineView
import dev.ccm.orrery.remote.feature.media.data.AndroidImageIo
import dev.ccm.orrery.remote.feature.media.data.AndroidSpeechEngine
import dev.ccm.orrery.remote.feature.media.data.MediaSource
import dev.ccm.orrery.remote.feature.media.data.RemoteMediaSource
import dev.ccm.orrery.remote.feature.media.domain.Dictation
import dev.ccm.orrery.remote.feature.media.domain.ImageIo
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.media.ui.MediaViewModel
import dev.ccm.orrery.remote.feature.media.ui.MicAction
import dev.ccm.orrery.remote.feature.media.ui.PhotoAction
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.CoroutineDispatcher

class MediaModule(
    host: RemoteHost,
    machines: MachineRepository,
    private val context: Context,
    io: CoroutineDispatcher,
    private val prefs: MediaPrefs,
) : MediaEntry, MediaUpload {
    val source: MediaSource = RemoteMediaSource(host, machines)
    private val images: ImageIo = AndroidImageIo(context, io)

    override fun supports(view: MachineView): Boolean = view.hasCap(PUT_CAP)

    override suspend fun upload(machineId: String, root: String, bytes: ByteArray): UploadOutcome {
        val flow = MediaFlow(MachineDeskCall(source.commands(machineId)), prefs, images.shrink)
        return try {
            val put = flow.sendImage(root) { bytes } ?: return UploadOutcome.Failed(mediaErrorText(MediaError.Failed))
            UploadOutcome.Done(put.path)
        } catch (error: MediaFailure) {
            UploadOutcome.Failed(mediaErrorText(error.error))
        }
    }

    @Composable
    override fun PhotoButton(
        machineId: String,
        root: String?,
        enabled: Boolean,
        onPath: (String) -> Unit,
        onToast: (UiText) -> Unit,
        modifier: Modifier,
    ) {
        val vm: MediaViewModel = viewModel(
            key = "media-$machineId",
            factory = viewModelFactory { initializer { MediaViewModel(machineId, source, images, prefs) } },
        )
        PhotoAction(vm, root, enabled, onPath, onToast, modifier)
    }

    @Composable
    override fun MicButton(
        enabled: Boolean,
        getText: () -> String,
        setText: (String) -> Unit,
        onToast: (UiText) -> Unit,
        modifier: Modifier,
    ) {
        val dictation = remember { Dictation(AndroidSpeechEngine(context), prefs) }
        MicAction(dictation, enabled, getText, setText, onToast, modifier)
    }
}

package dev.ccm.orrery.remote.feature.clip.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.clip.api.ClipEntry
import dev.ccm.orrery.remote.feature.clip.data.AndroidClipboard
import dev.ccm.orrery.remote.feature.clip.data.ClipSource
import dev.ccm.orrery.remote.feature.clip.data.RemoteClipSource
import dev.ccm.orrery.remote.feature.clip.domain.Clipboard
import dev.ccm.orrery.remote.feature.clip.ui.ClipListener
import dev.ccm.orrery.remote.feature.clip.ui.ClipTile
import dev.ccm.orrery.remote.feature.clip.ui.ClipViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost

class ClipModule(host: RemoteHost, context: Context) : ClipEntry {
    val source: ClipSource = RemoteClipSource(host)
    private val clipboard: Clipboard = AndroidClipboard(context)

    @Composable
    private fun vm(machineId: String, scope: String): ClipViewModel = viewModel(
        key = "clip-$scope-$machineId",
        factory = viewModelFactory { initializer { ClipViewModel(machineId, source, clipboard) } },
    )

    @Composable
    override fun Tile(machineId: String, onToast: (UiText) -> Unit, modifier: Modifier) {
        ClipTile(vm(machineId, "tile"), onToast, modifier)
    }

    @Composable
    override fun Listener(machineId: String, onToast: (UiText) -> Unit) {
        ClipListener(vm(machineId, "listener"), onToast)
    }
}

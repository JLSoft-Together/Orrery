package dev.ccm.orrery.remote.feature.clip.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.core.i18n.UiText

interface ClipEntry {
    @Composable
    fun Tile(machineId: String, onToast: (UiText) -> Unit, modifier: Modifier = Modifier)

    @Composable
    fun Listener(machineId: String, onToast: (UiText) -> Unit)
}

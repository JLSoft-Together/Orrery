package dev.ccm.orrery.remote.feature.media.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.core.i18n.UiText

interface MediaEntry {
    @Composable
    fun PhotoButton(
        machineId: String,
        root: String?,
        enabled: Boolean,
        onPath: (String) -> Unit,
        onToast: (UiText) -> Unit,
        modifier: Modifier = Modifier,
    )

    @Composable
    fun MicButton(
        enabled: Boolean,
        getText: () -> String,
        setText: (String) -> Unit,
        onToast: (UiText) -> Unit,
        modifier: Modifier = Modifier,
    )
}

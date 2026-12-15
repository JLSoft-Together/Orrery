package dev.ccm.orrery.remote.feature.quickcmd.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.core.i18n.UiText

interface QuickCmdEntry {
    @Composable
    fun Bar(
        machineId: String,
        paneKey: String,
        root: String?,
        branch: String?,
        enabled: Boolean,
        onRun: (String) -> Boolean,
        onToast: (UiText) -> Unit,
        modifier: Modifier,
    )
}

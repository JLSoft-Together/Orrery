package dev.ccm.orrery.remote.feature.prompts.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.core.i18n.UiText

interface PromptsEntry {
    @Composable
    fun Strip(
        machineId: String,
        paneKey: String,
        root: String?,
        enabled: Boolean,
        onInsert: (String) -> Boolean,
        onToast: (UiText) -> Unit,
        modifier: Modifier = Modifier,
    )
}

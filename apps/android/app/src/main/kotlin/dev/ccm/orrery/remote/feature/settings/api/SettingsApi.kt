package dev.ccm.orrery.remote.feature.settings.api

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.Modifier
import dev.ccm.orrery.remote.core.theme.ThemeChoice
import kotlinx.coroutines.flow.Flow

@Immutable
data class Appearance(
    val theme: ThemeChoice = ThemeChoice.System,
    val textScale: Float = 1f,
    val language: String? = null,
)

interface SettingsEntry {
    val appearance: Flow<Appearance>

    @Composable
    fun Body(machineId: String, modifier: Modifier = Modifier)

    fun applyLanguage(tag: String?)
}

@Immutable
class SettingsExtras(
    val security: (@Composable () -> Unit)? = null,
    val update: (@Composable () -> Unit)? = null,
    val push: (@Composable (String) -> Unit)? = null,
    val sleep: (@Composable () -> Unit)? = null,
)

package dev.ccm.orrery.remote.feature.update.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data object UpdateRoute : NavKey

interface UpdateEntry {
    suspend fun checkOnLaunch()

    @Composable
    fun Banner(onOpen: () -> Unit, modifier: Modifier = Modifier)

    @Composable
    fun Tile(modifier: Modifier = Modifier)
}

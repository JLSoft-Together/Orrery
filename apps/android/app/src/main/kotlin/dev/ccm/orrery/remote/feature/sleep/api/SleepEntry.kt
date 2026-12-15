package dev.ccm.orrery.remote.feature.sleep.api

import androidx.compose.runtime.Composable

interface SleepEntry {
    suspend fun note(kind: String)

    suspend fun isQuiet(kind: String, at: Long): Boolean

    suspend fun sync()

    @Composable
    fun Tile()
}

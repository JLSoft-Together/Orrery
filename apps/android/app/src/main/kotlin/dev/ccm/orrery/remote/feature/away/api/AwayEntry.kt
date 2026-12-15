package dev.ccm.orrery.remote.feature.away.api

import androidx.compose.runtime.Composable
import kotlinx.coroutines.flow.Flow

interface AwayEntry {
    fun ids(machineId: String): Flow<Set<String>?>

    fun onForeground(foreground: Boolean)

    @Composable
    fun Slot(machineId: String)
}

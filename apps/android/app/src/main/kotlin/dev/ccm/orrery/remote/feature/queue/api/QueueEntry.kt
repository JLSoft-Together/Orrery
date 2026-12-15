package dev.ccm.orrery.remote.feature.queue.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import kotlinx.coroutines.flow.Flow

interface QueueEntry {
    fun count(machineId: String): Flow<Int>

    @Composable
    fun OpenButton(machineId: String, onOpen: () -> Unit, modifier: Modifier = Modifier)

    @Composable
    fun Nudge(machineId: String, paneKey: String, onOpen: () -> Unit, modifier: Modifier = Modifier)
}

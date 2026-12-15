package dev.ccm.orrery.remote.feature.outbox.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

enum class Enqueued { Queued, Full, Rejected }

interface OutboxEntryPoint {
    suspend fun enqueue(machineId: String, paneKey: String, text: String): Enqueued

    @Composable
    fun Pending(
        machineId: String,
        paneKey: String,
        onEdit: (String) -> Unit,
        modifier: Modifier,
    )
}

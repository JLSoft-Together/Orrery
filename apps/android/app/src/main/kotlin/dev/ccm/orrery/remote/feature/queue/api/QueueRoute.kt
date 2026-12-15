package dev.ccm.orrery.remote.feature.queue.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class QueueRoute(val machineId: String) : NavKey

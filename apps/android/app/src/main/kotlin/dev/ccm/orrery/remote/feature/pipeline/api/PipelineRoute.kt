package dev.ccm.orrery.remote.feature.pipeline.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class PipelineRoute(val machineId: String) : NavKey

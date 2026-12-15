package dev.ccm.orrery.remote.feature.checklist.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class ChecklistRoute(val machineId: String, val root: String) : NavKey

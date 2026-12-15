package dev.ccm.orrery.remote.feature.workspace.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class OpenPaneRoute(val machineId: String) : NavKey

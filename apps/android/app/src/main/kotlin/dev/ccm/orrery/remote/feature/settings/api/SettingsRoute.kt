package dev.ccm.orrery.remote.feature.settings.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class SettingsRoute(val machineId: String) : NavKey

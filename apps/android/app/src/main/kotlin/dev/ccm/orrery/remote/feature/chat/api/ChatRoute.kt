package dev.ccm.orrery.remote.feature.chat.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class ChatRoute(val machineId: String, val paneKey: String) : NavKey

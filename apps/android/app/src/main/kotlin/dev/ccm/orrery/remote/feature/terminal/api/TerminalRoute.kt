package dev.ccm.orrery.remote.feature.terminal.api

import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class TerminalRoute(val machineId: String, val paneKey: String, val sessionId: String? = null) : NavKey

package dev.ccm.orrery.remote.feature.chat.api

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.workspace.api.WorkspaceRoute
import kotlinx.serialization.Serializable

@Serializable
data class ChatHomeRoute(val machineId: String) : NavKey

fun machineHomeRoute(machineId: String, chatEnabled: Boolean): NavKey =
    if (chatEnabled) ChatHomeRoute(machineId) else WorkspaceRoute(machineId)

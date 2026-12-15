package dev.ccm.orrery.remote.feature.inbox.api

import androidx.compose.runtime.Composable
import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data object AllInboxRoute : NavKey

data class InboxTarget(val machineId: String, val paneKey: String, val sessionId: String?, val chat: Boolean)

interface InboxEntry {
    @Composable
    fun Machine(machineId: String, onOpen: (InboxTarget) -> Unit, actions: @Composable () -> Unit)
}

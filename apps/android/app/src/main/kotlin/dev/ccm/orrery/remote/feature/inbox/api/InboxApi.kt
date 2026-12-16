package dev.ccm.orrery.remote.feature.inbox.api

import androidx.compose.runtime.Composable
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import kotlinx.serialization.Serializable

@Serializable
data object AllInboxRoute : NavKey

data class InboxTarget(val machineId: String, val paneKey: String, val sessionId: String?, val chat: Boolean)

fun inboxRoute(target: InboxTarget): NavKey =
    if (target.chat) ChatRoute(target.machineId, target.paneKey) else TerminalRoute(target.machineId, target.paneKey, target.sessionId)

data class NeedsChoice(val index: Int, val label: String)

data class NeedsItem(
    val key: String,
    val machineId: String,
    val machineName: String,
    val paneKey: String,
    val sessionId: String?,
    val chat: Boolean,
    val agent: String?,
    val rail: String,
    val title: String,
    val tab: String,
    val reason: String,
    val text: String?,
    val sinceMillis: Long?,
    val live: Boolean,
    val sig: String?,
    val choices: List<NeedsChoice>,
    val canSnooze: Boolean,
    val file: String? = null,
    val peer: String? = null,
)

interface InboxEntry {
    fun machines(): kotlinx.coroutines.flow.Flow<List<MachineLive>>

    fun needs(): kotlinx.coroutines.flow.Flow<List<NeedsItem>>

    @Composable
    fun Machine(machineId: String, onOpen: (InboxTarget) -> Unit, actions: @Composable () -> Unit)
}

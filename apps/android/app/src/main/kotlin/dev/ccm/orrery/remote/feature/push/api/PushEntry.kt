package dev.ccm.orrery.remote.feature.push.api

import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable

interface PushEntry {
    suspend fun onMessage(data: Map<String, String>, shown: Boolean)

    fun onNewToken(token: String)

    fun tapLink(payload: String?, action: String?): String?

    fun attach(activity: ComponentActivity)

    val links: kotlinx.coroutines.flow.StateFlow<String?>

    fun offerTap(payload: String?, action: String?)

    fun offerData(data: Map<String, String>)

    fun consumeLink(link: String)

    fun onResume()

    fun showStopped(machine: String, pane: String)

    suspend fun pushedWaiting(now: Long): Map<String, Pair<Int, Long>>

    fun requestPause()

    @Composable
    fun PausePromptHost()

    @Composable
    fun SettingsSection(machineId: String)
}

interface PushOwner {
    val pushEntry: PushEntry
}

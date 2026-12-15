package dev.ccm.orrery.remote.feature.monitor.api

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.navigation3.runtime.NavKey
import kotlinx.serialization.Serializable

@Serializable
data class MonitorRoute(val machineId: String, val terminalId: String) : NavKey

interface MonitorEntry {
    @Composable
    fun Tab(machineId: String, onOpenPane: (terminalId: String) -> Unit, modifier: Modifier = Modifier, topBar: Boolean = true)

    @Composable
    fun Detail(machineId: String, terminalId: String, onBack: () -> Unit, onOpenPane: (terminalId: String) -> Unit, modifier: Modifier = Modifier)

    @Composable
    fun TimelineStrip(machineId: String, terminalId: String?, modifier: Modifier = Modifier)
}

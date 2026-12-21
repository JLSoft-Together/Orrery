package dev.ccm.orrery.remote.feature.settings.di

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.ui.Modifier
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.feature.settings.api.SettingsRoute

fun EntryProviderScope<NavKey>.settingsEntries(graph: AppGraph) {
    entry<SettingsRoute> { route ->
        Box(Modifier.fillMaxSize().navigationBarsPadding()) { graph.settings.Body(route.machineId) }
    }
}

package dev.ccm.orrery.remote.feature.update.di

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.update.api.UpdateRoute

fun EntryProviderScope<NavKey>.updateEntries(graph: AppGraph, navigator: Navigator) {
    entry<UpdateRoute> {
        Column(Modifier.fillMaxSize().statusBarsPadding()) {
            OrreryTopBar(title = stringResource(R.string.upd_title), onBack = navigator::back, backDescription = stringResource(R.string.back))
            Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 8.dp).navigationBarsPadding()) {
                graph.update.Tile()
            }
        }
    }
}

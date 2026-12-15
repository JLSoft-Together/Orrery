package dev.ccm.orrery.remote.feature.testdev.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.testdev.api.TestDevRoute
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevScreen
import dev.ccm.orrery.remote.feature.testdev.ui.TestDevViewModel
import dev.ccm.orrery.remote.feature.viewers.api.RunLogRoute

fun EntryProviderScope<NavKey>.testDevEntries(module: TestDevModule, navigator: Navigator) {
    entry<TestDevRoute> { route ->
        val vm: TestDevViewModel = viewModel(
            key = "testdev-${route.machineId}",
            factory = viewModelFactory { initializer { TestDevViewModel(route.machineId, module.source, module.auth) } },
        )
        TestDevScreen(
            vm = vm,
            onBack = navigator::back,
            onOpenLog = { app ->
                val title = app.name.ifEmpty { app.pkg }
                navigator.go(RunLogRoute(route.machineId, app.session, title, app.cwd))
            },
        )
    }
}

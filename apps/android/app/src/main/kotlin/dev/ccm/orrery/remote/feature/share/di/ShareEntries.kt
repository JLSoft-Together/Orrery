package dev.ccm.orrery.remote.feature.share.di

import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.core.nav.Navigator
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.share.api.ShareRoute
import dev.ccm.orrery.remote.feature.share.ui.ShareScreen
import dev.ccm.orrery.remote.feature.share.ui.ShareViewModel

fun EntryProviderScope<NavKey>.shareEntries(module: ShareModule, navigator: Navigator) {
    entry<ShareRoute> { route ->
        val vm: ShareViewModel = viewModel(
            key = "share-${route.token}",
            factory = viewModelFactory { initializer { ShareViewModel(route.token, module.inbox, module.source, module.upload, module.drafts) } },
        )
        ShareScreen(
            vm = vm,
            onBack = navigator::back,
            onOpen = { open -> navigator.replace(ChatRoute(open.machineId, open.paneKey)) },
        )
    }
}

package dev.ccm.orrery.remote.feature.pairing.di

import android.os.Build
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import androidx.navigation3.runtime.EntryProviderScope
import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.pairing.api.PairLinkInbox
import dev.ccm.orrery.remote.feature.pairing.api.PairingRoute
import dev.ccm.orrery.remote.feature.pairing.data.PairingGatewayImpl
import dev.ccm.orrery.remote.feature.pairing.domain.NoNotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.NotifyAsk
import dev.ccm.orrery.remote.feature.pairing.domain.PairGateway
import dev.ccm.orrery.remote.feature.pairing.ui.PairScreen
import dev.ccm.orrery.remote.feature.pairing.ui.PairViewModel
import dev.ccm.orrery.remote.remote.connection.ConnectionDeps
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.machines.friendlyDeviceName
import dev.ccm.orrery.remote.remote.pairing.PairCrypto
import dev.ccm.orrery.remote.remote.pairing.Pairing
import dev.ccm.orrery.remote.remote.pairing.RustPairCrypto
import kotlinx.coroutines.CoroutineDispatcher

const val DEVICE_NAME_FALLBACK = "Android phone"

class PairingModule(
    deps: ConnectionDeps,
    io: CoroutineDispatcher,
    onPaired: suspend (Machine) -> Unit,
    crypto: PairCrypto = RustPairCrypto,
    val notifyAsk: NotifyAsk = NoNotifyAsk,
) {
    val pairing: Pairing = Pairing(
        crypto = crypto,
        connector = deps.connector,
        keys = deps.keys,
        machines = deps.machines,
        deviceName = friendlyDeviceName(DEVICE_NAME_FALLBACK, Build.MANUFACTURER, Build.MODEL),
        clock = deps.clock,
        discovery = deps.discovery,
        config = deps.config,
    )
    val gateway: PairGateway = PairingGatewayImpl(pairing, crypto, io, onPaired)
    val links: PairLinkInbox = PairLinkInbox(deps.clock::nowMillis)
}

fun EntryProviderScope<NavKey>.pairingEntries(module: PairingModule, onClose: () -> Unit, onPaired: (String) -> Unit) {
    entry<PairingRoute> { route ->
        val vm: PairViewModel = viewModel(
            factory = viewModelFactory { initializer { PairViewModel(module.gateway, route.request()) } },
        )
        PairScreen(vm, onClose = onClose, onPaired = onPaired, startInPaste = route.paste, notifyAsk = module.notifyAsk)
    }
}

package dev.ccm.orrery.remote.feature.settings.di

import android.content.Context
import androidx.activity.compose.LocalOnBackPressedDispatcherOwner
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.BuildConfig
import dev.ccm.orrery.remote.core.prefs.AppPrefs
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.settings.api.Appearance
import dev.ccm.orrery.remote.feature.settings.api.SettingsEntry
import dev.ccm.orrery.remote.feature.settings.api.SettingsExtras
import dev.ccm.orrery.remote.feature.settings.data.AndroidLocaleApplier
import dev.ccm.orrery.remote.feature.settings.data.RemoteSettingsSource
import dev.ccm.orrery.remote.feature.settings.domain.SettingsSource
import dev.ccm.orrery.remote.feature.settings.domain.resolveAppearance
import dev.ccm.orrery.remote.feature.settings.ui.SettingsActions
import dev.ccm.orrery.remote.feature.settings.ui.SettingsScreen
import dev.ccm.orrery.remote.feature.settings.ui.SettingsViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged

class SettingsModule(
    host: RemoteHost,
    machines: MachineRepository,
    viewPrefs: ViewPrefsRepository,
    prefs: AppPrefs,
    context: Context,
    private val extras: SettingsExtras = SettingsExtras(),
    val source: SettingsSource = RemoteSettingsSource(host, machines, viewPrefs, prefs),
) : SettingsEntry {
    private val locale = AndroidLocaleApplier(context)

    override val appearance: Flow<Appearance> =
        combine(source.look, source.desktop, ::resolveAppearance).distinctUntilChanged()

    private var explicitLanguage = false

    override fun applyLanguage(tag: String?) {
        if (tag != null) explicitLanguage = true
        if (tag != null || explicitLanguage) locale.apply(tag)
    }

    @Composable
    override fun Body(machineId: String, modifier: Modifier) {
        val vm: SettingsViewModel = viewModel(
            key = "settings-$machineId",
            factory = viewModelFactory { initializer { SettingsViewModel(machineId, source) } },
        )
        val state by vm.state.collectAsStateWithLifecycle()
        val back = LocalOnBackPressedDispatcherOwner.current?.onBackPressedDispatcher
        val actions = remember(vm, back) {
            SettingsActions(
                onTheme = vm::setTheme,
                onLanguage = vm::setLanguage,
                onFollow = vm::setFollowDesktop,
                onTextScale = vm::setTextScale,
                onAskForget = vm::askForget,
                onCancelForget = vm::cancelForget,
                onConfirmForget = { vm.confirmForget { back?.onBackPressed() } },
            )
        }
        SettingsScreen(state, actions, extras, BuildConfig.VERSION_NAME, modifier, machineId)
    }
}

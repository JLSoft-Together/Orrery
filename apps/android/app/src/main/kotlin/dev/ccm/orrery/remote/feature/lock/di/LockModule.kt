package dev.ccm.orrery.remote.feature.lock.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.lock.api.LockEntry
import dev.ccm.orrery.remote.feature.lock.data.ActivityRef
import dev.ccm.orrery.remote.feature.lock.data.BiometricDeviceAuth
import dev.ccm.orrery.remote.feature.lock.domain.AppLock
import dev.ccm.orrery.remote.feature.lock.domain.DeviceAuth
import dev.ccm.orrery.remote.feature.lock.domain.MonotonicClock
import dev.ccm.orrery.remote.feature.lock.ui.LockControls
import dev.ccm.orrery.remote.feature.lock.ui.LockControlsActions
import dev.ccm.orrery.remote.feature.lock.ui.LockGate
import dev.ccm.orrery.remote.feature.lock.ui.LockSettingsViewModel
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import dev.ccm.orrery.remote.remote.command.authPassed
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.stateIn

class LockModule(
    kv: SecureKv,
    clock: AppClock,
    auth: DeviceAuth? = null,
    context: Context? = null,
    scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
    mono: MonotonicClock = MonotonicClock { android.os.SystemClock.elapsedRealtime() },
) : LockEntry {
    private val activities = ActivityRef()
    private val deviceAuth: DeviceAuth = auth ?: BiometricDeviceAuth(
        requireNotNull(context).applicationContext,
        activities,
    ) { context.getString(R.string.lock_reason) }

    val lock = AppLock(deviceAuth, kv, scope, clock, mono)

    override val shut: StateFlow<Boolean> = lock.state.map { it.shut }.stateIn(scope, SharingStarted.Eagerly, lock.state.value.shut)

    override val hostLocked: StateFlow<Boolean> = lock.state.map { it.hostLocked }.stateIn(scope, SharingStarted.Eagerly, lock.state.value.hostLocked)

    suspend fun load() = lock.load()

    fun onForeground(value: Boolean) {
        if (value) lock.appResumed() else lock.appPaused()
    }

    override suspend fun confirm(): AuthOutcome = lock.confirm()

    override suspend fun authorizeNow(): Boolean = try {
        authPassed(lock.confirm())
    } catch (error: kotlin.coroutines.cancellation.CancellationException) {
        throw error
    } catch (error: Exception) {
        false
    }

    override fun lockIfExpired() = lock.lockIfExpired()

    override fun attach(activity: FragmentActivity) = activities.attach(activity)

    @Composable
    override fun Gate(content: @Composable () -> Unit) = LockGate(lock, content)

    @Composable
    override fun SettingsSection() {
        val vm: LockSettingsViewModel = viewModel(key = "lock-settings", factory = viewModelFactory { initializer { LockSettingsViewModel(lock) } })
        val state by vm.state.collectAsStateWithLifecycle()
        LockControls(state, LockControlsActions(vm::setEnabled, vm::setTimeout, vm::confirmTurnOff, vm::cancelTurnOff))
    }
}

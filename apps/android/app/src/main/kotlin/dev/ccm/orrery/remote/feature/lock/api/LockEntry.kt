package dev.ccm.orrery.remote.feature.lock.api

import androidx.compose.runtime.Composable
import androidx.fragment.app.FragmentActivity
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import kotlinx.coroutines.flow.StateFlow

interface LockEntry {
    val shut: StateFlow<Boolean>

    val hostLocked: StateFlow<Boolean>

    suspend fun confirm(): AuthOutcome

    suspend fun authorizeNow(): Boolean

    fun lockIfExpired()

    fun attach(activity: FragmentActivity)

    @Composable
    fun Gate(content: @Composable () -> Unit)

    @Composable
    fun SettingsSection()
}

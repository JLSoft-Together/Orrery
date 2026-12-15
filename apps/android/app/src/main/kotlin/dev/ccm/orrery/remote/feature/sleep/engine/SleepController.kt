package dev.ccm.orrery.remote.feature.sleep.engine

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.sleep.domain.SleepConfig
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class SleepController(private val kv: SecureKv, private val digest: SleepDigest) {
    private val state = MutableStateFlow(SleepConfig())
    private var touched = false

    val config: StateFlow<SleepConfig> = state.asStateFlow()

    suspend fun sync() {
        val loaded = readSleepConfig(kv)
        if (!touched) state.value = loaded
        digest.refresh()
    }

    suspend fun update(next: SleepConfig) {
        touched = true
        state.value = next
        try {
            writeSleepConfig(kv, next)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            return
        }
        if (next.enabled) digest.refresh() else digest.clear()
    }
}

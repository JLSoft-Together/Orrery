package dev.ccm.orrery.remote.core.lifecycle

import androidx.lifecycle.DefaultLifecycleObserver
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class AppForeground(lifecycle: Lifecycle) {
    private val state = MutableStateFlow(lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED))

    val flow: StateFlow<Boolean> = state.asStateFlow()

    val isForeground: Boolean
        get() = state.value

    init {
        lifecycle.addObserver(object : DefaultLifecycleObserver {
            override fun onStart(owner: LifecycleOwner) {
                state.value = true
            }

            override fun onStop(owner: LifecycleOwner) {
                state.value = false
            }
        })
    }
}

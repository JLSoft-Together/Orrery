package dev.ccm.orrery.remote.remote.connection

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

class BackoffGate(private val scope: CoroutineScope) {
    private var timer: Job? = null
    private var wait: CompletableDeferred<Unit>? = null

    val waiting: Boolean
        get() = wait?.isCompleted == false

    fun wake(): Boolean {
        timer?.cancel()
        timer = null
        val pending = wait
        wait = null
        return pending?.complete(Unit) == true
    }

    suspend fun pause(millis: Long) {
        val gate = CompletableDeferred<Unit>()
        wait = gate
        timer = scope.launch {
            delay(millis)
            gate.complete(Unit)
        }
        gate.await()
    }
}

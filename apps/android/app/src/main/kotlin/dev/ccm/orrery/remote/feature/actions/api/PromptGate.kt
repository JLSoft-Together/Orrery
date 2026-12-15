package dev.ccm.orrery.remote.feature.actions.api

import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

class PromptGate<T : Any> {
    private val current = MutableStateFlow<T?>(null)
    private var waiter: CompletableDeferred<Boolean>? = null

    val request: StateFlow<T?> = current.asStateFlow()

    suspend fun ask(value: T): Boolean {
        val mine = CompletableDeferred<Boolean>()
        val previous = synchronized(this) {
            val old = waiter
            waiter = mine
            current.value = value
            old
        }
        previous?.complete(false)
        try {
            return mine.await()
        } finally {
            synchronized(this) {
                if (waiter === mine) {
                    waiter = null
                    current.value = null
                }
            }
        }
    }

    fun answer(ok: Boolean) {
        val target = synchronized(this) {
            val old = waiter
            waiter = null
            current.value = null
            old
        }
        target?.complete(ok)
    }
}

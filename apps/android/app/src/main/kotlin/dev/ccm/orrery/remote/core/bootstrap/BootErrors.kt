package dev.ccm.orrery.remote.core.bootstrap

import dev.ccm.orrery.remote.core.log.AppLog
import dev.ccm.orrery.remote.core.log.errorLabel
import java.util.concurrent.CopyOnWriteArrayList

enum class BootErrorSource { Uncaught, Coroutine, Boot }

fun interface BootErrorSink {
    fun record(error: Throwable, fatal: Boolean, source: BootErrorSource)
}

class BootErrorRouter(
    sinks: List<BootErrorSink> = emptyList(),
    private val nonFatal: (Throwable) -> Boolean = { false },
) {
    private val sinks = CopyOnWriteArrayList(sinks)
    private val dispatching = ThreadLocal<Boolean>()

    fun addSink(sink: BootErrorSink) {
        sinks.add(sink)
    }

    fun onUncaught(error: Throwable) = dispatch(error, fatal = true, source = BootErrorSource.Uncaught)

    fun onCoroutine(error: Throwable): Boolean {
        dispatch(error, fatal = !nonFatal(error), source = BootErrorSource.Coroutine)
        return true
    }

    fun dispatch(error: Throwable, fatal: Boolean, source: BootErrorSource) {
        if (dispatching.get() == true) return
        dispatching.set(true)
        try {
            for (sink in sinks) {
                try {
                    sink.record(error, fatal, source)
                } catch (t: Throwable) {
                    AppLog.w(TAG, "error sink threw", t)
                }
            }
        } finally {
            dispatching.set(false)
        }
    }

    companion object {
        const val TAG = "boot"

        fun logging(): BootErrorRouter = BootErrorRouter(
            sinks = listOf(BootErrorSink { error, fatal, source -> AppLog.e(TAG, "${source.name} fatal=$fatal ${errorLabel(error)}") }),
        )
    }
}

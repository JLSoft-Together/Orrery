package dev.ccm.orrery.remote.core.crash

import java.io.File

object CrashReport {
    const val MAX_FRAMES = 40
    const val MAX_CAUSES = 5

    fun format(error: Throwable, thread: String, nowMillis: Long, version: String): String = buildString {
        append("at=").append(nowMillis).append('\n')
        append("version=").append(version).append('\n')
        append("thread=").append(sanitizeThread(thread)).append('\n')
        var current: Throwable? = error
        var depth = 0
        val seen = HashSet<Throwable>()
        while (current != null && depth < MAX_CAUSES && seen.add(current)) {
            append(if (depth == 0) "error=" else "cause=").append(current.javaClass.name).append('\n')
            current.stackTrace.take(MAX_FRAMES).forEach { frame ->
                append("  ").append(frame.className).append('.').append(frame.methodName)
                if (frame.lineNumber >= 0) append(':').append(frame.lineNumber)
                append('\n')
            }
            current = current.cause
            depth++
        }
    }

    private fun sanitizeThread(name: String): String = name.filter { it.isLetterOrDigit() || it in "-_ #." }.take(64)
}

class CrashGuard(
    private val file: File,
    private val version: String,
    private val now: () -> Long = System::currentTimeMillis,
    private val onCrash: (Throwable) -> Unit = {},
) {
    fun install() {
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        if (previous is Handler) return
        Thread.setDefaultUncaughtExceptionHandler(Handler(previous))
    }

    fun record(thread: Thread, error: Throwable) {
        runCatching {
            file.parentFile?.mkdirs()
            file.writeText(CrashReport.format(error, thread.name, now(), version))
        }
        runCatching { onCrash(error) }
    }

    fun last(): String? = runCatching { file.takeIf { it.isFile }?.readText() }.getOrNull()

    fun clear() {
        file.delete()
    }

    private inner class Handler(private val next: Thread.UncaughtExceptionHandler?) : Thread.UncaughtExceptionHandler {
        override fun uncaughtException(t: Thread, e: Throwable) {
            record(t, e)
            next?.uncaughtException(t, e)
        }
    }

    companion object {
        const val DIR = "crash"
        const val FILE = "last_crash.txt"
    }
}

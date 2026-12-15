package dev.ccm.orrery.remote.core.log

import android.util.Log

enum class LogLevel { Debug, Info, Warn, Error }

fun interface LogSink {
    fun write(level: LogLevel, tag: String, message: String, error: Throwable?)
}

class LogcatSink(private val verbose: Boolean) : LogSink {
    override fun write(level: LogLevel, tag: String, message: String, error: Throwable?) {
        if (!verbose && (level == LogLevel.Debug || level == LogLevel.Info)) return
        val text = if (error == null) message else "$message (${errorLabel(error)})"
        val name = "Orrery.$tag".take(MAX_TAG)
        when (level) {
            LogLevel.Debug -> Log.d(name, text)
            LogLevel.Info -> Log.i(name, text)
            LogLevel.Warn -> Log.w(name, text)
            LogLevel.Error -> Log.e(name, text)
        }
    }

    private companion object {
        const val MAX_TAG = 23
    }
}

fun errorLabel(error: Throwable): String {
    val chain = generateSequence(error) { it.cause }.take(MAX_CAUSES).map { it.javaClass.name }.toList()
    return chain.joinToString(" <- ")
}

private const val MAX_CAUSES = 5

object AppLog {
    @Volatile
    var sink: LogSink = LogSink { _, _, _, _ -> }

    fun d(tag: String, message: String) = sink.write(LogLevel.Debug, tag, message, null)

    fun i(tag: String, message: String) = sink.write(LogLevel.Info, tag, message, null)

    fun w(tag: String, message: String, error: Throwable? = null) = sink.write(LogLevel.Warn, tag, message, error)

    fun e(tag: String, message: String, error: Throwable? = null) = sink.write(LogLevel.Error, tag, message, error)
}

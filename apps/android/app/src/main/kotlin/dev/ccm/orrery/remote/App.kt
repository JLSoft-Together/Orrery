package dev.ccm.orrery.remote

import android.app.Application
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.log.AppLog
import dev.ccm.orrery.remote.core.log.LogcatSink

class App : Application() {
    lateinit var graph: AppGraph
        private set

    override fun onCreate() {
        super.onCreate()
        AppLog.sink = LogcatSink(verbose = BuildConfig.DEBUG)
        graph = AppGraph(this)
        graph.start()
    }
}

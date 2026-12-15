package dev.ccm.orrery.remote

import android.app.Application
import dev.ccm.orrery.remote.core.di.AppGraph
import dev.ccm.orrery.remote.core.log.AppLog
import dev.ccm.orrery.remote.core.log.LogcatSink
import dev.ccm.orrery.remote.feature.push.api.PushEntry
import dev.ccm.orrery.remote.feature.push.api.PushOwner
import dev.ccm.orrery.remote.feature.push.data.FirebaseBoot

class App : Application(), PushOwner {
    lateinit var graph: AppGraph
        private set

    override fun onCreate() {
        super.onCreate()
        AppLog.sink = LogcatSink(verbose = BuildConfig.DEBUG)
        FirebaseBoot.restore(this)
        graph = AppGraph(this)
        graph.start()
    }

    override val pushEntry: PushEntry
        get() = graph.push
}

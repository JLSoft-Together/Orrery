package dev.ccm.orrery.remote

import android.app.Application
import dev.ccm.orrery.remote.core.di.AppGraph

class App : Application() {
    lateinit var graph: AppGraph
        private set

    override fun onCreate() {
        super.onCreate()
        graph = AppGraph(this)
    }
}

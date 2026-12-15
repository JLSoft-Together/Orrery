package dev.ccm.orrery.remote.feature.apkinstall.ui

import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkInstallFlow
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch

class ApkInstallController(private val flow: ApkInstallFlow, auto: Boolean, private val openSettings: () -> Unit) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private var inSettings = false

    val ui: StateFlow<ApkSheetUi> = combine(flow.state, flow.route) { s, r -> ApkSheetUi(flow.offer, s, r) }
        .stateIn(scope, SharingStarted.Eagerly, ApkSheetUi(flow.offer, flow.state.value, flow.route.value))

    init {
        if (auto) start()
    }

    fun start() {
        scope.launch { flow.start() }
    }

    fun cancel() = flow.cancel()

    fun settings() {
        inSettings = true
        openSettings()
    }

    fun onResumed() {
        if (!inSettings) return
        inSettings = false
        if (flow.state.value.phase == ApkPhase.NeedPermission) start()
    }

    fun dispose() {
        flow.cancel()
        scope.cancel()
    }
}

package dev.ccm.orrery.remote.feature.apkinstall.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.feature.apkinstall.api.ApkInstallEntry
import dev.ccm.orrery.remote.feature.apkinstall.api.ReleasePackage
import dev.ccm.orrery.remote.feature.apkinstall.data.RedirectApkSource
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkPhase
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkInstallPanel
import dev.ccm.orrery.remote.feature.apkinstall.data.AndroidApkInstaller
import dev.ccm.orrery.remote.feature.apkinstall.data.APK_CHUNK_TIMEOUT_MILLIS
import dev.ccm.orrery.remote.feature.apkinstall.data.HttpApkSource
import dev.ccm.orrery.remote.feature.apkinstall.data.RelayApkSource
import dev.ccm.orrery.remote.feature.apkinstall.data.RelayCommandFailed
import dev.ccm.orrery.remote.feature.apkinstall.domain.ApkOffer
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkInstallFlow
import dev.ccm.orrery.remote.feature.apkinstall.engine.ApkRelay
import dev.ccm.orrery.remote.feature.apkinstall.engine.cleanApkDir
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkInstallController
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkInstallSheet
import dev.ccm.orrery.remote.feature.apkinstall.ui.ApkSheetActions
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull

const val APK_RELAY_CONNECT_WAIT_MILLIS = 25_000L
const val RELEASE_FAR_FUTURE_EXP = 4_102_444_800L

data class ApkTap(val offer: ApkOffer, val auto: Boolean, val token: Long)

class ApkInstallModule(context: Context, private val host: RemoteHost, private val scope: CoroutineScope) : ApkInstallEntry {
    private val installer = AndroidApkInstaller(context)
    private val pending = MutableStateFlow<ApkTap?>(null)
    private var counter = 0L

    fun sweep() {
        scope.launch { runCatching { cleanApkDir(installer.dir, olderThanMillis = 60 * 60_000L) } }
    }

    override fun offer(raw: String?, machine: String?, auto: Boolean): Boolean {
        val offer = ApkOffer.parse(raw, machine) ?: return false
        pending.value = ApkTap(offer, auto, ++counter)
        return true
    }

    fun relayFor(machine: String?): ApkRelay? {
        val id = machine ?: return null
        var entered = false
        return RelayApkSource(
            connect = {
                val m = host.machines.get(id)
                if (m == null || m.revoked) return@RelayApkSource false
                val connection = host.bundle(id).connection
                entered = id !in host.live.value
                connection.connect()
                withTimeoutOrNull(APK_RELAY_CONNECT_WAIT_MILLIS) {
                    connection.states.first { it.status == LinkStatus.Ready || it.status == LinkStatus.Revoked || it.status == LinkStatus.ProtoTooOld }
                }?.status == LinkStatus.Ready
            },
            chunk = { fields ->
                val session = host.find(id)?.connection?.session ?: throw RelayCommandFailed("offline")
                try {
                    session.request("apk.chunk", fields, APK_CHUNK_TIMEOUT_MILLIS)
                } catch (e: RemoteCommandException) {
                    throw RelayCommandFailed(e.code)
                }
            },
            release = {
                if (entered && id !in host.live.value) scope.launch { host.find(id)?.connection?.disconnect() }
                entered = false
            },
        )
    }

    fun flowFor(tap: ApkTap): ApkInstallFlow =
        ApkInstallFlow(tap.offer, HttpApkSource(), installer, installer.dir, relay = if (tap.offer.ticket != null) relayFor(tap.offer.machine) else null)

    @Composable
    override fun ReleasePanel(release: ReleasePackage, onStarted: () -> Unit, modifier: Modifier) {
        val controller = remember(release) {
            val offer = ApkOffer(listOf(release.url), release.size, release.sha256, exp = RELEASE_FAR_FUTURE_EXP, app = "Orrery Remote", variant = release.version)
            ApkInstallController(ApkInstallFlow(offer, RedirectApkSource(), installer, installer.dir), false, installer::openSettings)
        }
        DisposableEffect(controller) { onDispose { controller.dispose() } }
        LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { controller.onResumed() }
        val ui by controller.ui.collectAsStateWithLifecycle()
        val started = ui.state.phase == ApkPhase.Started
        LaunchedEffect(started) { if (started) onStarted() }
        ApkInstallPanel(ui.state, ApkSheetActions(controller::start, controller::cancel, controller::settings) {}, modifier)
    }

    @Composable
    override fun Host(shut: Boolean) {
        val tap by pending.collectAsStateWithLifecycle()
        val current = tap ?: return
        if (shut) return
        val controller = remember(current.token) { ApkInstallController(flowFor(current), current.auto, installer::openSettings) }
        DisposableEffect(controller) { onDispose { controller.dispose() } }
        LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { controller.onResumed() }
        val ui by controller.ui.collectAsStateWithLifecycle()
        val close = { pending.compareAndSet(current, null) }
        OrreryBottomSheet(onDismiss = { close() }) {
            ApkInstallSheet(ui, ApkSheetActions(controller::start, controller::cancel, controller::settings) { close() })
        }
    }
}

package dev.ccm.orrery.remote.feature.update.di

import android.content.Context
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.apkinstall.api.ApkInstallEntry
import dev.ccm.orrery.remote.feature.apkinstall.api.ReleasePackage
import dev.ccm.orrery.remote.feature.update.api.UpdateEntry
import dev.ccm.orrery.remote.feature.update.data.HttpReleaseFeed
import dev.ccm.orrery.remote.feature.update.data.readAppBuild
import dev.ccm.orrery.remote.feature.update.engine.ReleaseFeed
import dev.ccm.orrery.remote.feature.update.engine.UpdateController
import dev.ccm.orrery.remote.feature.update.ui.UpdateBanner
import dev.ccm.orrery.remote.feature.update.ui.UpdateTile
import kotlinx.coroutines.launch

class UpdateModule(
    kv: SecureKv,
    context: Context,
    versionName: String,
    now: () -> Long,
    private val apk: () -> ApkInstallEntry,
    feed: ReleaseFeed = HttpReleaseFeed(),
) : UpdateEntry {
    val controller = UpdateController(kv, feed, { readAppBuild(context.applicationContext, versionName) }, now)

    override suspend fun checkOnLaunch() = controller.checkOnLaunch()

    @Composable
    override fun Banner(onOpen: () -> Unit, modifier: Modifier) {
        val state by controller.state.collectAsStateWithLifecycle()
        val scope = rememberCoroutineScope()
        if (!state.showBanner) return
        UpdateBanner(state.release!!.version, onOpen, { scope.launch { controller.dismiss() } }, modifier)
    }

    @Composable
    override fun Tile(modifier: Modifier) {
        val state by controller.state.collectAsStateWithLifecycle()
        val scope = rememberCoroutineScope()
        UpdateTile(state, { scope.launch { controller.checkNow() } }, modifier) { release ->
            val file = release.apk!!
            apk().ReleasePanel(
                ReleasePackage(file.url, file.size, file.sha256!!, release.version),
                onStarted = { scope.launch { controller.markInstalling(release) } },
            )
        }
    }
}

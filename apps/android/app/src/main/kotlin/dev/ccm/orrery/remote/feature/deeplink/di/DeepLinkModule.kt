package dev.ccm.orrery.remote.feature.deeplink.di

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import dev.ccm.orrery.remote.feature.deeplink.api.DeepLinkInbox
import dev.ccm.orrery.remote.feature.deeplink.api.LinkNav
import dev.ccm.orrery.remote.feature.deeplink.api.LinkPort
import dev.ccm.orrery.remote.feature.deeplink.api.LinkSurface
import dev.ccm.orrery.remote.feature.deeplink.engine.DeepLinkRunner
import dev.ccm.orrery.remote.feature.deeplink.ui.DeepLinkHost

class DeepLinkModule(
    private val port: LinkPort,
    nowMillis: () -> Long,
    lockIfExpired: () -> Unit,
) {
    val inbox = DeepLinkInbox(nowMillis, lockIfExpired)
    val surface = LinkSurface()

    @Composable
    fun Host(shut: Boolean, nav: LinkNav) {
        val runner = remember(nav) { DeepLinkRunner(port, nav, surface) }
        DeepLinkHost(inbox, surface, runner, shut)
    }
}

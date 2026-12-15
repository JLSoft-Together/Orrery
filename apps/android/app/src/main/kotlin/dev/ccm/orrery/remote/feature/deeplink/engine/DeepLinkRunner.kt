package dev.ccm.orrery.remote.feature.deeplink.engine

import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.actions.api.MenuAnswerer
import dev.ccm.orrery.remote.feature.actions.api.StopController
import dev.ccm.orrery.remote.feature.actions.api.StopTarget
import dev.ccm.orrery.remote.feature.chat.api.ChatRoute
import dev.ccm.orrery.remote.feature.chat.api.machineHomeRoute
import dev.ccm.orrery.remote.feature.deeplink.api.LinkActiveActions
import dev.ccm.orrery.remote.feature.deeplink.api.LinkNav
import dev.ccm.orrery.remote.feature.deeplink.api.LinkPort
import dev.ccm.orrery.remote.feature.deeplink.api.LinkSurface
import dev.ccm.orrery.remote.feature.deeplink.domain.DeepLink
import dev.ccm.orrery.remote.feature.deeplink.domain.LINK_WAIT_MILLIS
import dev.ccm.orrery.remote.feature.deeplink.domain.PaneAction
import dev.ccm.orrery.remote.feature.deeplink.domain.PanePeek
import dev.ccm.orrery.remote.feature.deeplink.domain.PaneProbe
import dev.ccm.orrery.remote.feature.deeplink.domain.probePane
import dev.ccm.orrery.remote.feature.home.api.HomeRoute
import dev.ccm.orrery.remote.feature.queue.api.QueueRoute
import dev.ccm.orrery.remote.feature.terminal.api.TerminalRoute
import dev.ccm.orrery.remote.feature.testdev.api.TestDevRoute
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withTimeoutOrNull

class DeepLinkRunner(
    private val port: LinkPort,
    private val nav: LinkNav,
    private val surface: LinkSurface,
    private val waitMillis: Long = LINK_WAIT_MILLIS,
) {
    suspend fun run(link: DeepLink) {
        if (link is DeepLink.Sleep) {
            nav.reset(listOf(HomeRoute))
            return
        }
        val machineId = machineOf(link)
        if (!port.known(machineId)) {
            surface.toast(ToastMessage(UiText.Res(R.string.link_unknown_machine)))
            return
        }
        port.select(machineId)
        val first = port.feed(machineId).first()
        nav.reset(listOf(HomeRoute, machineHomeRoute(machineId, first.view.chatEnabled)))
        when (link) {
            is DeepLink.Machine, DeepLink.Sleep -> Unit
            is DeepLink.Queue -> nav.go(QueueRoute(machineId))
            is DeepLink.TestDev -> if (first.view.hasCap("qadev")) nav.go(TestDevRoute(machineId))
            is DeepLink.Pane -> openPane(link, machineId)
        }
    }

    private fun machineOf(link: DeepLink): String = when (link) {
        DeepLink.Sleep -> ""
        is DeepLink.Machine -> link.machineId
        is DeepLink.Queue -> link.machineId
        is DeepLink.TestDev -> link.machineId
        is DeepLink.Pane -> link.machineId
    }

    private suspend fun openPane(link: DeepLink.Pane, machineId: String) {
        val probes = port.feed(machineId).map { probePane(it.view, link.paneKey) }
        val result = withTimeoutOrNull(waitMillis) { probes.first { it !is PaneProbe.Waiting } } ?: return
        if (result !is PaneProbe.Found) {
            surface.toast(ToastMessage(UiText.Res(R.string.link_pane_gone)))
            return
        }
        val pane = result.pane
        nav.go(if (pane.agent && pane.chatEnabled) ChatRoute(machineId, pane.key) else TerminalRoute(machineId, pane.key, pane.sessionId))
        when (val action = link.action) {
            PaneAction.Open -> Unit
            is PaneAction.Menu -> runMenu(machineId, pane, action)
            PaneAction.Stop -> runStop(machineId, pane)
        }
    }

    private fun actionsFor(machineId: String, name: () -> String?, connected: () -> Boolean): LinkActiveActions {
        val commands = port.commands(machineId)
        val toast = { text: UiText -> surface.toast(ToastMessage(text)) }
        val actions = LinkActiveActions(
            MenuAnswerer(commands, name, toast),
            StopController(commands, connected, name, toast, onStopped = { port.stopped(machineId, it.paneKey) }),
        )
        surface.publish(actions)
        return actions
    }

    private suspend fun runMenu(machineId: String, pane: PanePeek, action: PaneAction.Menu) {
        val feed = port.feed(machineId).first()
        if (!roleAllows(feed.view.role, RoleNeed.Chat)) {
            surface.toast(ToastMessage(roleNeedMessage(RoleNeed.Chat)))
            return
        }
        val actions = actionsFor(machineId, { feed.machineName.ifEmpty { null } }, { feed.link.isReady })
        actions.answerer.answer(pane.key, pane.menu, action.sig, action.index)
    }

    private suspend fun runStop(machineId: String, pane: PanePeek) {
        val ready = withTimeoutOrNull(waitMillis) { port.feed(machineId).first { it.link.isReady && !it.view.stale } }
        if (ready == null) {
            surface.toast(ToastMessage(UiText.Res(R.string.stop_offline)))
            return
        }
        if (!roleAllows(ready.view.role, RoleNeed.Chat)) {
            surface.toast(ToastMessage(roleNeedMessage(RoleNeed.Chat)))
            return
        }
        val actions = actionsFor(machineId, { ready.machineName.ifEmpty { null } }, { port.commands(machineId).link.isReady })
        actions.stopper.stop(StopTarget(pane.key, pane.title, pane.running, pane.sinceMillis))
    }
}

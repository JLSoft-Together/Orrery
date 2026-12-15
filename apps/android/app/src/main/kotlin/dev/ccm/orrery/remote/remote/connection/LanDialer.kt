package dev.ccm.orrery.remote.remote.connection

import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.link.LinkReason
import dev.ccm.orrery.remote.remote.link.LinkRoute
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.link.LinkStatus
import dev.ccm.orrery.remote.remote.machines.Machine
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

class Opened(val socket: WireSocket, val route: LinkRoute, val endpoint: LanEndpoint?)

class RelayOpen private constructor(val opened: Opened?, val failure: LinkState?) {
    companion object {
        fun opened(opened: Opened) = RelayOpen(opened, null)

        fun failed(failure: LinkState) = RelayOpen(null, failure)
    }
}

private const val DISCOVERY_FLOOR_MILLIS = 500L

private suspend fun tryEndpoint(deps: ConnectionDeps, endpoint: LanEndpoint, timeoutMillis: Long): Opened? = try {
    Opened(deps.connector.connect(RelayUrls.lan(endpoint.host, endpoint.port), timeoutMillis), LinkRoute.Lan, endpoint)
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    null
}

suspend fun openLan(deps: ConnectionDeps, machine: Machine, scope: CoroutineScope): Opened? {
    val budget = deps.config.lanBudgetMillis
    val startedAt = deps.clock.nowMillis()
    val result = CompletableDeferred<Opened?>()
    val outstanding = AtomicInteger(0)

    suspend fun settle(opened: Opened?) {
        val left = outstanding.decrementAndGet()
        if (opened != null) {
            if (!result.complete(opened)) opened.socket.close()
        } else if (left == 0) {
            result.complete(null)
        }
    }

    val known = machine.lastHost?.let { LanEndpoint(it, machine.lastPort ?: deps.config.lanPort) }
    if (known != null) outstanding.incrementAndGet()
    outstanding.incrementAndGet()
    if (known != null) scope.launch { settle(tryEndpoint(deps, known, budget)) }
    scope.launch {
        val opened = try {
            val found = deps.discovery.find(machine.id, budget)
            if (found == null || found == known) {
                null
            } else {
                val left = budget - (deps.clock.nowMillis() - startedAt)
                tryEndpoint(deps, found, left.coerceAtLeast(DISCOVERY_FLOOR_MILLIS))
            }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            null
        }
        settle(opened)
    }
    return result.await()
}

suspend fun openRelay(deps: ConnectionDeps, machine: Machine, nowSeconds: Long): RelayOpen {
    val url = machine.relayUrl
    val token = machine.relayToken
    if (url == null || token == null) {
        return RelayOpen.failed(LinkState(status = LinkStatus.Offline, reason = LinkReason.NoRoute))
    }
    if (token.expired(nowSeconds)) {
        return RelayOpen.failed(LinkState(status = LinkStatus.Offline, reason = LinkReason.TokenExpired))
    }
    return try {
        val socket = deps.connector.connect(RelayUrls.phone(url, machine.id, token.token), deps.config.relayConnectTimeoutMillis)
        RelayOpen.opened(Opened(socket, LinkRoute.Relay, null))
    } catch (error: CancellationException) {
        throw error
    } catch (error: Exception) {
        RelayOpen.failed(LinkState(status = LinkStatus.Reconnecting, route = LinkRoute.Relay, reason = LinkReason.NetworkLost))
    }
}

suspend fun openRoute(deps: ConnectionDeps, machine: Machine, scope: CoroutineScope, isCurrent: () -> Boolean): RelayOpen {
    val lan = openLan(deps, machine, scope)
    if (!isCurrent()) {
        lan?.socket?.close()
        return RelayOpen.failed(LinkState())
    }
    if (lan != null) return RelayOpen.opened(lan)
    val relay = openRelay(deps, machine, deps.clock.nowMillis() / 1000)
    if (relay.failure != null) return relay
    if (!isCurrent()) {
        relay.opened?.socket?.close()
        return RelayOpen.failed(LinkState())
    }
    return relay
}

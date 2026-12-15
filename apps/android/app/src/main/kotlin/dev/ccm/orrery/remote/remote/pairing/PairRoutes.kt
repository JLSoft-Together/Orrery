package dev.ccm.orrery.remote.remote.pairing

import dev.ccm.orrery.remote.remote.connection.RelayUrls
import dev.ccm.orrery.remote.remote.discovery.LanDiscovery
import dev.ccm.orrery.remote.remote.discovery.LanEndpoint
import dev.ccm.orrery.remote.remote.wire.WireConnector
import dev.ccm.orrery.remote.remote.wire.WireSocket
import java.util.Base64
import java.util.concurrent.atomic.AtomicInteger
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.cancelChildren
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.intOrNull

data class QrRoutes(val lan: List<LanEndpoint> = emptyList(), val ticket: String? = null)

private val TICKET = Regex("^[A-Za-z0-9_-]{22}$")
private val PORT = Regex("^[0-9]{1,5}$")

internal fun endpointOf(item: String): LanEndpoint? {
    val at = item.lastIndexOf(':')
    if (at <= 0) return null
    val host = item.substring(0, at)
    val portText = item.substring(at + 1)
    if (host.contains(':') || !PORT.matches(portText)) return null
    val port = portText.toInt()
    if (port < 1 || port > 65535) return null
    return LanEndpoint(host, port)
}

private fun decodeBase64Url(text: String): ByteArray {
    val trimmed = text.trim().trimEnd('=')
    val padded = trimmed.padEnd((trimmed.length + 3) / 4 * 4, '=')
    return Base64.getUrlDecoder().decode(padded)
}

fun readQrRoutes(text: String): QrRoutes = try {
    val json = Json.parseToJsonElement(decodeBase64Url(text).toString(Charsets.UTF_8))
    val version = ((json as? JsonObject)?.get("v") as? JsonPrimitive)?.takeIf { !it.isString }?.intOrNull
    if (json !is JsonObject || version != 2) {
        QrRoutes()
    } else {
        val lan = (json["lan"] as? JsonArray).orEmpty().mapNotNull { item ->
            (item as? JsonPrimitive)?.takeIf { it.isString }?.content?.let(::endpointOf)
        }
        val pt = (json["pt"] as? JsonPrimitive)?.takeIf { it.isString }?.content
        QrRoutes(lan = lan, ticket = pt?.takeIf { TICKET.matches(it) })
    }
} catch (error: Exception) {
    QrRoutes()
}

class OpenedLan(val socket: WireSocket, val endpoint: LanEndpoint)

fun lanUrl(endpoint: LanEndpoint): String = RelayUrls.lan(endpoint.host, endpoint.port)

private suspend fun attempt(connector: WireConnector, endpoint: LanEndpoint, budgetMillis: Long): OpenedLan? = try {
    OpenedLan(connector.connect(lanUrl(endpoint), budgetMillis), endpoint)
} catch (error: CancellationException) {
    throw error
} catch (error: Exception) {
    null
}

suspend fun openPairLan(
    connector: WireConnector,
    candidates: List<LanEndpoint>,
    discovery: LanDiscovery,
    machineId: String,
    budgetMillis: Long,
): OpenedLan? = coroutineScope {
    val result = CompletableDeferred<OpenedLan?>()
    val tried = LinkedHashSet<LanEndpoint>()
    val outstanding = AtomicInteger(1)

    suspend fun settle(opened: OpenedLan?) {
        val left = outstanding.decrementAndGet()
        if (opened != null) {
            if (!result.complete(opened)) opened.socket.close()
        } else if (left == 0) {
            result.complete(null)
        }
    }

    for (endpoint in candidates) {
        if (!tried.add(endpoint)) continue
        outstanding.incrementAndGet()
        launch { settle(attempt(connector, endpoint, budgetMillis)) }
    }
    launch {
        val opened = try {
            val found = discovery.find(machineId, budgetMillis)
            if (found == null || !synchronized(tried) { tried.add(found) }) null else attempt(connector, found, budgetMillis)
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            null
        }
        settle(opened)
    }
    val winner = withTimeoutOrNull(budgetMillis) { result.await() }
    if (winner == null) result.complete(null)
    coroutineContext.cancelChildren()
    winner
}

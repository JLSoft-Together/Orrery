package dev.ccm.orrery.remote.core.nav

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.core.i18n.resolve
import dev.ccm.orrery.remote.core.kit.ConfirmAskDialog
import dev.ccm.orrery.remote.core.kit.OrreryToastHost
import dev.ccm.orrery.remote.remote.command.errorMessage
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.store.ConfirmAsk
import dev.ccm.orrery.remote.remote.wire.RemoteCommandException
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flatMapLatest
import kotlinx.coroutines.flow.flowOf
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch

data class PendingConfirm(val machineId: String, val asks: List<ConfirmAsk>)

fun firstPendingConfirm(byMachine: Map<String, List<ConfirmAsk>>): PendingConfirm? =
    byMachine.entries.firstOrNull { it.value.isNotEmpty() }?.let { PendingConfirm(it.key, it.value) }

@OptIn(ExperimentalCoroutinesApi::class)
fun pendingConfirms(host: RemoteHost): Flow<PendingConfirm?> =
    host.all.flatMapLatest { bundles ->
        if (bundles.isEmpty()) {
            flowOf(null)
        } else {
            val feeds = bundles.map { (id, bundle) -> bundle.store.view.map { id to it.confirms } }
            combine(feeds) { pairs -> firstPendingConfirm(pairs.toMap()) }
        }
    }.distinctUntilChanged()

suspend fun confirmFailure(answer: suspend () -> Unit): UiText? =
    try {
        answer()
        null
    } catch (error: CancellationException) {
        throw error
    } catch (error: RemoteCommandException) {
        errorMessage(error.code, error.detail == "role")
    } catch (_: Exception) {
        errorMessage("internal")
    }

@Composable
fun ConfirmHost(host: RemoteHost, nowMillis: () -> Long) {
    val feed = remember(host) { pendingConfirms(host) }
    val pending by feed.collectAsStateWithLifecycle(initialValue = null)
    val scope = rememberCoroutineScope()
    val snack = remember { SnackbarHostState() }
    val resources = LocalContext.current.resources
    pending?.let { current ->
        val machineId = current.machineId
        ConfirmAskDialog(current.asks, nowMillis, scope = machineId) { cid, ok, done ->
            scope.launch {
                val failure = confirmFailure { host.find(machineId)?.store?.answerConfirm(cid, ok) }
                done()
                if (failure != null) {
                    snack.currentSnackbarData?.dismiss()
                    snack.showSnackbar(failure.resolve(resources))
                }
            }
        }
    }
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.BottomCenter) { OrreryToastHost(snack) }
}

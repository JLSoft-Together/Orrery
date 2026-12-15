package dev.ccm.orrery.remote.feature.pairing.api

import android.app.Activity
import android.content.Intent
import dev.ccm.orrery.remote.feature.pairing.domain.PairLinkParser
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequest
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequestGate
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow

object PairIntents {
    const val PAIR_EXTRA = "pairQr"
    private const val SHELL_PACKAGE = "com.android.shell"

    fun take(activity: Activity, intent: Intent?): PairRequest? {
        if (intent == null) return null
        val link = intent.data?.takeIf { intent.action == Intent.ACTION_VIEW }?.toString()
        if (link != null) {
            val qr = PairLinkParser.parse(link) ?: return null
            intent.data = null
            return PairRequest(qr, fromShell = false, fromLink = true)
        }
        val qr = intent.getStringExtra(PAIR_EXTRA)
        if (qr.isNullOrEmpty()) return null
        intent.removeExtra(PAIR_EXTRA)
        return PairRequest(qr, fromShell = isFromShell(activity, intent))
    }

    private fun isFromShell(activity: Activity, intent: Intent): Boolean {
        val forged = intent.hasExtra(Intent.EXTRA_REFERRER) || intent.hasExtra(Intent.EXTRA_REFERRER_NAME)
        if (forged) return false
        return activity.referrer?.host == SHELL_PACKAGE || activity.callingPackage == SHELL_PACKAGE
    }
}

class PairLinkInbox(nowMillis: () -> Long) {
    private val gate = PairRequestGate(nowMillis)
    private val state = MutableStateFlow<PairingRoute?>(null)

    val pending: StateFlow<PairingRoute?> = state.asStateFlow()

    fun offer(request: PairRequest) {
        if (gate.accept(request)) state.value = PairingRoute.of(request)
    }

    fun consume(route: PairingRoute) {
        state.compareAndSet(route, null)
    }
}

package dev.ccm.orrery.remote.feature.pairing.api

import androidx.navigation3.runtime.NavKey
import dev.ccm.orrery.remote.feature.pairing.domain.PairRequest
import kotlinx.serialization.Serializable

@Serializable
data class PairingRoute(
    val qr: String? = null,
    val fromShell: Boolean = false,
    val fromLink: Boolean = false,
    val paste: Boolean = false,
) : NavKey {
    fun request(): PairRequest? = qr?.let { PairRequest(it, fromShell, fromLink) }

    companion object {
        fun of(request: PairRequest) = PairingRoute(request.qr, request.fromShell, request.fromLink)
    }
}

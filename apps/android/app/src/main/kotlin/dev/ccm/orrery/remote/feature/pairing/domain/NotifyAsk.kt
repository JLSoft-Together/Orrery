package dev.ccm.orrery.remote.feature.pairing.domain

const val NOTIFY_PERMISSION_SDK = 33

fun shouldAskNotify(sdk: Int, granted: Boolean, askedBefore: Boolean): Boolean =
    sdk >= NOTIFY_PERMISSION_SDK && !granted && !askedBefore

interface NotifyAsk {
    suspend fun needed(): Boolean

    fun markAsked()
}

object NoNotifyAsk : NotifyAsk {
    override suspend fun needed(): Boolean = false

    override fun markAsked() = Unit
}

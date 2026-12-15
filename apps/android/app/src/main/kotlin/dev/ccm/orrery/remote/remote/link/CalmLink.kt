package dev.ccm.orrery.remote.remote.link

const val CALM_GRACE_MILLIS = 3_000L

class CalmView(val link: LinkState?, val deadlineMillis: Long?)

class CalmTracker(private val graceMillis: Long = CALM_GRACE_MILLIS) {
    private val since = HashMap<String, Long>()
    private val settled = HashMap<String, LinkState>()

    fun view(id: String, link: LinkState, nowMillis: Long): CalmView {
        if (!link.status.isConnecting()) {
            since.remove(id)
            settled[id] = link
            return CalmView(link, null)
        }
        val start = since.getOrPut(id) { nowMillis }
        val deadline = start + graceMillis
        if (nowMillis >= deadline) return CalmView(link, null)
        return CalmView(settled[id]?.takeIf { it.isReady }, deadline)
    }

    fun forget(id: String) {
        since.remove(id)
        settled.remove(id)
    }

    fun retain(ids: Set<String>) {
        since.keys.retainAll(ids)
        settled.keys.retainAll(ids)
    }
}

fun LinkStatus.isConnecting(): Boolean =
    this == LinkStatus.Discovering || this == LinkStatus.Handshaking || this == LinkStatus.Reconnecting

fun LinkState.showsRetryBanner(): Boolean =
    status == LinkStatus.Reconnecting || status == LinkStatus.Offline || status == LinkStatus.Discovering || status == LinkStatus.Handshaking

package dev.ccm.orrery.remote.remote.pairing

const val LOOPBACK_HOST = "127.0.0.1"

object PairAddressRules {
    private fun octets(ip: String): List<Int>? {
        val parts = ip.split('.')
        if (parts.size != 4) return null
        val out = ArrayList<Int>(4)
        for (part in parts) {
            val n = part.toIntOrNull() ?: return null
            if (n < 0 || n > 255) return null
            out += n
        }
        return out
    }

    fun sameSubnet24(a: String, b: String): Boolean {
        val x = octets(a) ?: return false
        val y = octets(b) ?: return false
        return x[0] == y[0] && x[1] == y[1] && x[2] == y[2]
    }

    fun lanMatchesPhone(lanHosts: Iterable<String>, phoneIps: Iterable<String>): Boolean =
        lanHosts.any { host -> phoneIps.any { ip -> sameSubnet24(host, ip) } }

    fun lanHosts(qr: QrData): List<String> = qr.lan.map { it.host }

    fun hasLoopback(qr: QrData): Boolean = qr.lan.any { it.host == LOOPBACK_HOST }

    fun firstIp(qr: QrData, skipLoopback: Boolean = false): String? {
        for (endpoint in qr.lan) {
            if (!skipLoopback || endpoint.host != LOOPBACK_HOST) return endpoint.host
        }
        if (skipLoopback && qr.lan.isNotEmpty()) return null
        val host = qr.host
        if (host.isNullOrEmpty()) return null
        if (skipLoopback && host == LOOPBACK_HOST) return null
        return host
    }
}

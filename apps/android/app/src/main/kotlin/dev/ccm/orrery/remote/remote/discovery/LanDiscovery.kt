package dev.ccm.orrery.remote.remote.discovery

data class LanEndpoint(val host: String, val port: Int) {
    override fun toString(): String = "$host:$port"
}

fun interface LanDiscovery {
    suspend fun find(machineId: String, timeoutMillis: Long): LanEndpoint?
}

object NoDiscovery : LanDiscovery {
    override suspend fun find(machineId: String, timeoutMillis: Long): LanEndpoint? = null
}

object DiscoveryRules {
    const val SERVICE_TYPE = "_orrery._tcp"
    val MACHINE_KEYS = listOf("machine", "machineId", "id")

    fun machineOf(attributes: Map<String, String>): String? =
        MACHINE_KEYS.firstNotNullOfOrNull { key -> attributes[key]?.takeIf { it.isNotEmpty() } }

    fun pickHost(addresses: List<String>): String? = addresses.firstOrNull { !it.contains(':') }
}

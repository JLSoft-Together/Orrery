package dev.ccm.orrery.remote.feature.migration.domain

sealed interface LegacyRead {
    data object Empty : LegacyRead
    data object KeyMissing : LegacyRead
    data class Unsupported(val support: CipherSupport.Unsupported) : LegacyRead
    data class Failed(val reason: String) : LegacyRead
    data class Ok(val values: Map<String, String>, val failedKeys: List<String>) : LegacyRead
}

enum class MigrationVerdict { NothingToMigrate, Migratable, Partial, RepairNeeded }

data class MigrationReport(
    val verdict: MigrationVerdict,
    val storeState: String,
    val secureKeys: List<String>,
    val decrypted: Int,
    val failedKeys: List<String>,
    val staticKeyValid: Boolean,
    val publicKeyPrefix: String?,
    val deviceIdPresent: Boolean,
    val machines: Int,
    val liveMachines: Int,
    val machinesWithToken: Int,
    val tookMs: Long,
)

object MigrationPlanner {
    fun report(read: LegacyRead, machines: List<LegacyMachine>, tookMs: Long, publicKeyOf: (ByteArray) -> ByteArray?): MigrationReport {
        val values = (read as? LegacyRead.Ok)?.values.orEmpty()
        val failed = (read as? LegacyRead.Ok)?.failedKeys.orEmpty()
        val staticKey = values[LegacyMachines.STATIC_KEY]?.let(FlutterSecureFormat::decodeUrlKey)?.takeIf { it.size == 32 }
        val public = staticKey?.let(publicKeyOf)
        val live = machines.filter { !it.revoked }
        val withToken = live.count { values.containsKey(LegacyMachines.tokenKey(it.id)) }
        val verdict = when {
            read is LegacyRead.Empty && machines.isEmpty() -> MigrationVerdict.NothingToMigrate
            read !is LegacyRead.Ok -> if (machines.isEmpty()) MigrationVerdict.NothingToMigrate else MigrationVerdict.RepairNeeded
            public == null || !values.containsKey(LegacyMachines.DEVICE_ID) -> if (live.isEmpty()) MigrationVerdict.NothingToMigrate else MigrationVerdict.RepairNeeded
            failed.isNotEmpty() -> MigrationVerdict.Partial
            else -> MigrationVerdict.Migratable
        }
        return MigrationReport(
            verdict = verdict,
            storeState = stateName(read),
            secureKeys = values.keys.map(::maskKey).sorted(),
            decrypted = values.size,
            failedKeys = failed.map(::maskKey),
            staticKeyValid = public != null,
            publicKeyPrefix = public?.take(6)?.joinToString("") { "%02x".format(it) },
            deviceIdPresent = values.containsKey(LegacyMachines.DEVICE_ID),
            machines = machines.size,
            liveMachines = live.size,
            machinesWithToken = withToken,
            tookMs = tookMs,
        )
    }

    fun maskKey(key: String): String =
        if (key.startsWith(LegacyMachines.TOKEN_PREFIX)) LegacyMachines.TOKEN_PREFIX + "*" else key

    private fun stateName(read: LegacyRead): String = when (read) {
        LegacyRead.Empty -> "empty"
        LegacyRead.KeyMissing -> "key-missing"
        is LegacyRead.Unsupported -> "unsupported:${read.support.keyAlgorithm}/${read.support.storageAlgorithm}"
        is LegacyRead.Failed -> "failed:${read.reason}"
        is LegacyRead.Ok -> "ok"
    }
}

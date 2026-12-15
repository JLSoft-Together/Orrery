package dev.ccm.orrery.remote.feature.migration.domain

sealed interface LegacyRead {
    data object Empty : LegacyRead
    data object KeyMissing : LegacyRead
    data class Unsupported(val support: CipherSupport.Unsupported) : LegacyRead
    data class Failed(val reason: String) : LegacyRead
    data class Ok(val values: Map<String, String>, val failedKeys: List<String>) : LegacyRead
}

fun interface LegacySource {
    fun read(): LegacyRead
}

fun interface LegacyCleaner {
    fun delete(): Boolean
}

fun interface LegacyMachinesSource {
    fun read(): List<LegacyMachine>
}

data class Tombstone(
    val state: String?,
    val atMillis: Long,
    val count: Int = 0,
    val kept: Int = 0,
    val attempts: Int = 0,
    val repair: Boolean = false,
) {
    val finished: Boolean
        get() = state != null

    companion object {
        const val DONE = "done"
        const val NONE = "none"
        const val FAILED_PREFIX = "failed:"
    }
}

interface TombstoneStore {
    fun read(): Tombstone?

    fun write(tombstone: Tombstone)
}

class MemoryTombstoneStore(var value: Tombstone? = null) : TombstoneStore {
    override fun read(): Tombstone? = value

    override fun write(tombstone: Tombstone) {
        value = tombstone
    }
}

object MigrationReason {
    const val EMPTY = "empty"
    const val KEY_MISSING = "key-missing"
    const val UNSUPPORTED = "unsupported"
    const val PARTIAL = "partial"
    const val VERIFY = "verify"
    const val WRITE = "write"
    const val READ = "read"

    fun of(state: String?): String? = state?.takeIf { it.startsWith(Tombstone.FAILED_PREFIX) }?.removePrefix(Tombstone.FAILED_PREFIX)
}

sealed interface MigrationOutcome {
    val needsRepair: Boolean
        get() = false

    val blocksBoot: Boolean
        get() = false

    data class Skipped(val tombstone: Tombstone) : MigrationOutcome {
        override val needsRepair: Boolean
            get() = tombstone.repair

        val reason: String?
            get() = MigrationReason.of(tombstone.state)
    }

    data object Fresh : MigrationOutcome

    data class Migrated(val written: Int, val kept: Int, val legacyDeleted: Boolean) : MigrationOutcome

    data class Retry(val reason: String, val attempt: Int) : MigrationOutcome {
        override val blocksBoot: Boolean
            get() = true
    }

    data class Failed(val reason: String, override val needsRepair: Boolean) : MigrationOutcome
}

fun MigrationOutcome.failureReason(): String? = when (this) {
    is MigrationOutcome.Failed -> reason
    is MigrationOutcome.Skipped -> reason
    is MigrationOutcome.Retry -> reason
    else -> null
}

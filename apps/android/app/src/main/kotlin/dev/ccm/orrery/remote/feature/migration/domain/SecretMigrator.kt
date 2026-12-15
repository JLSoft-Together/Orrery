package dev.ccm.orrery.remote.feature.migration.domain

import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import kotlin.coroutines.cancellation.CancellationException

class SecretMigrator(
    private val legacy: LegacySource,
    private val cleaner: LegacyCleaner,
    private val tombstones: TombstoneStore,
    private val target: SecureKv,
    private val machines: LegacyMachinesSource,
    private val clock: AppClock,
    private val maxAttempts: Int = MAX_ATTEMPTS,
) {
    suspend fun run(): MigrationOutcome {
        val stone = tombstones.read()
        if (stone != null && stone.finished) return MigrationOutcome.Skipped(stone)
        val attempts = stone?.attempts ?: 0
        return when (val read = legacy.read()) {
            LegacyRead.Empty -> onEmpty(attempts)
            LegacyRead.KeyMissing -> fail(MigrationReason.KEY_MISSING, attempts)
            is LegacyRead.Unsupported -> fail(MigrationReason.UNSUPPORTED, attempts)
            is LegacyRead.Failed -> retry(MigrationReason.READ, attempts)
            is LegacyRead.Ok -> copy(read, attempts)
        }
    }

    private suspend fun onEmpty(attempts: Int): MigrationOutcome {
        if (liveMachines() > 0 && !identityPresent()) return fail(MigrationReason.EMPTY, attempts)
        tombstones.write(Tombstone(Tombstone.NONE, clock.nowMillis(), attempts = attempts))
        return MigrationOutcome.Fresh
    }

    private suspend fun copy(read: LegacyRead.Ok, attempts: Int): MigrationOutcome {
        var written = 0
        var kept = 0
        var mismatch = false
        var writeError = false
        for ((key, value) in read.values) {
            try {
                if (target.read(key) != null) {
                    kept++
                    continue
                }
                target.write(key, value)
                if (target.read(key) == value) {
                    written++
                } else {
                    mismatch = true
                    target.delete(key)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                writeError = true
                undo(key)
            }
        }
        val reason = when {
            writeError -> MigrationReason.WRITE
            mismatch -> MigrationReason.VERIFY
            read.failedKeys.isNotEmpty() -> MigrationReason.PARTIAL
            else -> null
        }
        if (reason != null) return retry(reason, attempts)
        val deleted = runCatching { cleaner.delete() }.getOrDefault(false)
        tombstones.write(Tombstone(Tombstone.DONE, clock.nowMillis(), count = written, kept = kept, attempts = attempts))
        return MigrationOutcome.Migrated(written, kept, deleted)
    }

    private suspend fun undo(key: String) {
        try {
            target.delete(key)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            return
        }
    }

    private suspend fun retry(reason: String, attempts: Int): MigrationOutcome {
        val next = attempts + 1
        if (next >= maxAttempts) return fail(reason, next)
        tombstones.write(Tombstone(null, clock.nowMillis(), attempts = next))
        return MigrationOutcome.Retry(reason, next)
    }

    private suspend fun fail(reason: String, attempts: Int): MigrationOutcome {
        val repair = liveMachines() > 0 && !identityPresent()
        tombstones.write(Tombstone(Tombstone.FAILED_PREFIX + reason, clock.nowMillis(), attempts = attempts, repair = repair))
        return MigrationOutcome.Failed(reason, repair)
    }

    private fun liveMachines(): Int = runCatching { machines.read().count { !it.revoked } }.getOrDefault(0)

    private suspend fun identityPresent(): Boolean =
        target.read(LegacyMachines.STATIC_KEY) != null && target.read(LegacyMachines.DEVICE_ID) != null

    companion object {
        const val MAX_ATTEMPTS = 3
    }
}

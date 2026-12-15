package dev.ccm.orrery.remote.feature.migration.domain

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.core.secret.SecureKv
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SecretMigratorTest {
    private val identity = mapOf(
        LegacyMachines.STATIC_KEY to "c3RhdGlj",
        LegacyMachines.DEVICE_ID to "dev-1",
        "remote.relay_token.m1" to "tok",
        "applock.enabled" to "true",
    )
    private val machine = LegacyMachine("m1", "Mac", ByteArray(32), revoked = false, alias = null, raw = JsonObject(emptyMap()))

    private class FakeLegacy(var read: LegacyRead) : LegacySource {
        var reads = 0
        override fun read(): LegacyRead {
            reads++
            return read
        }
    }

    private class FakeCleaner(private val result: Boolean = true) : LegacyCleaner {
        var calls = 0
        override fun delete(): Boolean {
            calls++
            return result
        }
    }

    private class LyingKv(private val inner: MemorySecureKv, private val badKey: String) : SecureKv {
        override suspend fun read(key: String): String? = inner.read(key)?.let { if (key == badKey) "$it!" else it }
        override suspend fun write(key: String, value: String) = inner.write(key, value)
        override suspend fun delete(key: String) = inner.delete(key)
    }

    private val tombstones = MemoryTombstoneStore()
    private val kv = MemorySecureKv()
    private val cleaner = FakeCleaner()

    private fun migrator(
        legacy: LegacySource,
        target: SecureKv = kv,
        machines: List<LegacyMachine> = listOf(machine),
        clean: LegacyCleaner = cleaner,
    ) = SecretMigrator(legacy, clean, tombstones, target, { machines }, { 1_000L })

    @Test
    fun successCopiesVerifiesDeletesLegacyAndWritesTombstone() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList()))).run()
        assertEquals(MigrationOutcome.Migrated(written = 4, kept = 0, legacyDeleted = true), outcome)
        assertEquals(identity, kv.data)
        assertEquals(1, cleaner.calls)
        val stone = tombstones.value!!
        assertEquals(Tombstone.DONE, stone.state)
        assertEquals(4, stone.count)
        assertEquals(1_000L, stone.atMillis)
        assertFalse(stone.repair)
    }

    @Test
    fun rerunAfterSuccessIsSkippedAndDoesNotReadLegacy() = runTest {
        migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList()))).run()
        val again = FakeLegacy(LegacyRead.Ok(mapOf("x" to "y"), emptyList()))
        val outcome = migrator(again).run()
        assertTrue(outcome is MigrationOutcome.Skipped)
        assertEquals(0, again.reads)
        assertEquals(1, cleaner.calls)
        assertNull(kv.data["x"])
    }

    @Test
    fun existingValueWins() = runTest {
        kv.data[LegacyMachines.DEVICE_ID] = "newer"
        val outcome = migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList()))).run()
        assertEquals(MigrationOutcome.Migrated(written = 3, kept = 1, legacyDeleted = true), outcome)
        assertEquals("newer", kv.data[LegacyMachines.DEVICE_ID])
        assertEquals(1, tombstones.value!!.kept)
    }

    @Test
    fun partialDecryptKeepsLegacyAndCountsAttempts() = runTest {
        val legacy = FakeLegacy(LegacyRead.Ok(identity, listOf("push.configs")))
        val first = migrator(legacy).run()
        assertEquals(MigrationOutcome.Retry(MigrationReason.PARTIAL, 1), first)
        assertEquals(0, cleaner.calls)
        assertNull(tombstones.value!!.state)
        assertEquals(1, tombstones.value!!.attempts)
        assertEquals(MigrationOutcome.Retry(MigrationReason.PARTIAL, 2), migrator(legacy).run())
        val third = migrator(legacy).run()
        assertEquals(MigrationOutcome.Failed(MigrationReason.PARTIAL, needsRepair = false), third)
        assertEquals("failed:partial", tombstones.value!!.state)
        assertEquals(3, tombstones.value!!.attempts)
        assertEquals(0, cleaner.calls)
        assertTrue(migrator(legacy).run() is MigrationOutcome.Skipped)
        assertEquals(3, legacy.reads)
    }

    @Test
    fun readFailureRetriesThenSucceeds() = runTest {
        val legacy = FakeLegacy(LegacyRead.Failed("KeyStoreException"))
        val first = migrator(legacy).run()
        assertEquals(MigrationOutcome.Retry(MigrationReason.READ, 1), first)
        assertTrue(first.blocksBoot)
        legacy.read = LegacyRead.Ok(identity, emptyList())
        val second = migrator(legacy).run()
        assertTrue(second is MigrationOutcome.Migrated)
        assertEquals(Tombstone.DONE, tombstones.value!!.state)
        assertEquals(1, tombstones.value!!.attempts)
    }

    @Test
    fun verifyMismatchIsARetryAndNeverDeletesLegacy() = runTest {
        val lying = LyingKv(kv, "applock.enabled")
        val legacy = FakeLegacy(LegacyRead.Ok(identity, emptyList()))
        repeat(2) { assertTrue(migrator(legacy, target = lying).run() is MigrationOutcome.Retry) }
        val last = migrator(legacy, target = lying).run()
        assertEquals(MigrationOutcome.Failed(MigrationReason.VERIFY, needsRepair = false), last)
        assertEquals(0, cleaner.calls)
    }

    @Test
    fun writeErrorIsARetryAndLeavesNoHalfWrittenKey() = runTest {
        val throwing = object : SecureKv {
            override suspend fun read(key: String): String? = kv.read(key)
            override suspend fun write(key: String, value: String) {
                if (key == "applock.enabled") error("keystore busy")
                kv.write(key, value)
            }
            override suspend fun delete(key: String) = kv.delete(key)
        }
        val outcome = migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList())), target = throwing).run()
        assertEquals(MigrationOutcome.Retry(MigrationReason.WRITE, 1), outcome)
        assertNull(kv.data["applock.enabled"])
        assertEquals(0, cleaner.calls)
        val retry = migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList()))).run()
        assertEquals(MigrationOutcome.Migrated(written = 1, kept = 3, legacyDeleted = true), retry)
    }

    @Test
    fun unsupportedFailsAtOnceAndAsksForRepair() = runTest {
        val legacy = FakeLegacy(LegacyRead.Unsupported(CipherSupport.Unsupported("RSA_ECB_PKCS1Padding", "AES_CBC_PKCS7Padding")))
        val outcome = migrator(legacy).run()
        assertEquals(MigrationOutcome.Failed(MigrationReason.UNSUPPORTED, needsRepair = true), outcome)
        assertTrue(outcome.needsRepair)
        assertFalse(outcome.blocksBoot)
        assertEquals("failed:unsupported", tombstones.value!!.state)
        assertTrue(tombstones.value!!.repair)
        assertEquals(0, cleaner.calls)
        val skipped = migrator(legacy).run()
        assertTrue(skipped.needsRepair)
        assertEquals(MigrationReason.UNSUPPORTED, skipped.failureReason())
    }

    @Test
    fun keyMissingWithoutMachinesNeedsNoRepair() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.KeyMissing), machines = emptyList()).run()
        assertEquals(MigrationOutcome.Failed(MigrationReason.KEY_MISSING, needsRepair = false), outcome)
    }

    @Test
    fun freshInstallWritesNoneTombstone() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.Empty), machines = emptyList()).run()
        assertEquals(MigrationOutcome.Fresh, outcome)
        assertEquals(Tombstone.NONE, tombstones.value!!.state)
        assertEquals(0, cleaner.calls)
    }

    @Test
    fun emptyStoreWithMachinesAndNoIdentityAsksForRepair() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.Empty)).run()
        assertEquals(MigrationOutcome.Failed(MigrationReason.EMPTY, needsRepair = true), outcome)
    }

    @Test
    fun emptyStoreAfterAnInterruptedRunWithIdentityIsFine() = runTest {
        kv.data.putAll(identity)
        assertEquals(MigrationOutcome.Fresh, migrator(FakeLegacy(LegacyRead.Empty)).run())
    }

    @Test
    fun revokedMachinesDoNotTriggerRepair() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.Empty), machines = listOf(machine.copy(revoked = true))).run()
        assertEquals(MigrationOutcome.Fresh, outcome)
    }

    @Test
    fun cleanerFailureStillFinishesMigration() = runTest {
        val outcome = migrator(FakeLegacy(LegacyRead.Ok(identity, emptyList())), clean = FakeCleaner(result = false)).run()
        assertEquals(MigrationOutcome.Migrated(written = 4, kept = 0, legacyDeleted = false), outcome)
        assertEquals(Tombstone.DONE, tombstones.value!!.state)
    }
}

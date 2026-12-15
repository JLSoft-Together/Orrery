package dev.ccm.orrery.remote.feature.migration.di

import dev.ccm.orrery.remote.core.secret.MemorySecureKv
import dev.ccm.orrery.remote.feature.migration.domain.LegacyMachine
import dev.ccm.orrery.remote.feature.migration.domain.LegacyRead
import dev.ccm.orrery.remote.feature.migration.domain.MemoryTombstoneStore
import dev.ccm.orrery.remote.feature.migration.domain.MigrationOutcome
import dev.ccm.orrery.remote.feature.migration.domain.SecretMigrator
import dev.ccm.orrery.remote.feature.migration.ui.RepairCause
import dev.ccm.orrery.remote.feature.migration.ui.repairCause
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.runTest
import kotlinx.serialization.json.JsonObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test

class MigrationModuleTest {
    private val machine = LegacyMachine("m1", "Mac", ByteArray(32), revoked = false, alias = null, raw = JsonObject(emptyMap()))

    @Test
    fun ensureRunsOnceAndAckClearsRepair() = runTest {
        var reads = 0
        val stones = MemoryTombstoneStore()
        val migrator = SecretMigrator({ reads++; LegacyRead.KeyMissing }, { true }, stones, MemorySecureKv(), { listOf(machine) }, { 5L })
        val module = MigrationModule(migrator, stones, StandardTestDispatcher(testScheduler))
        val first = module.ensure()
        assertTrue(module.needsRepair)
        assertSame(first, module.ensure())
        assertEquals(1, reads)
        module.ackRepair()
        assertFalse(module.needsRepair)
        assertFalse(stones.value!!.repair)
        assertTrue(module.outcome.value is MigrationOutcome.Failed)
    }

    @Test
    fun ensureRerunsAfterARetry() = runTest {
        var reads = 0
        val stones = MemoryTombstoneStore()
        val migrator = SecretMigrator({ reads++; if (reads == 1) LegacyRead.Failed("x") else LegacyRead.Empty }, { true }, stones, MemorySecureKv(), { emptyList() }, { 5L })
        val module = MigrationModule(migrator, stones, StandardTestDispatcher(testScheduler))
        assertTrue(module.ensure().blocksBoot)
        assertEquals(MigrationOutcome.Fresh, module.ensure())
        assertEquals(2, reads)
    }

    @Test
    fun causeMapping() {
        assertEquals(RepairCause.KeyMissing, repairCause("key-missing"))
        assertEquals(RepairCause.Unsupported, repairCause("unsupported"))
        assertEquals(RepairCause.Missing, repairCause("empty"))
        assertEquals(RepairCause.Unreadable, repairCause("partial"))
        assertEquals(RepairCause.Unreadable, repairCause(null))
    }
}

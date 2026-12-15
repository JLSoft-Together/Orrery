package dev.ccm.orrery.remote.feature.migration.domain

import java.util.Base64
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class MigrationPlannerTest {
    private val mkey = Base64.getUrlEncoder().encodeToString(ByteArray(32) { 1 })
    private val staticKey = Base64.getUrlEncoder().encodeToString(ByteArray(32) { 2 })
    private val machinesJson = """
        [{"id":"m1","name":"Studio","mkey":"$mkey","pairedAt":1,"revoked":false,"alias":" Desk "},
         {"id":"m2","name":"Old","mkey":"$mkey","revoked":true},
         {"id":"bad","name":"Short","mkey":"AAAA"}]
    """.trimIndent()
    private val publicOf: (ByteArray) -> ByteArray? = { ByteArray(32) { 9 } }

    @Test
    fun parsesMachinesAndSkipsBadKeys() {
        val list = LegacyMachines.parse(machinesJson)
        assertEquals(listOf("m1", "m2"), list.map { it.id })
        assertEquals("Desk", list[0].alias)
        assertTrue(list[1].revoked)
        assertEquals(emptyList<LegacyMachine>(), LegacyMachines.parse("{not json"))
    }

    @Test
    fun fullStoreIsMigratableAndMasksTokens() {
        val values = mapOf(
            LegacyMachines.STATIC_KEY to staticKey,
            LegacyMachines.DEVICE_ID to "dev-1",
            LegacyMachines.tokenKey("m1") to "secret-token",
        )
        val report = MigrationPlanner.report(LegacyRead.Ok(values, emptyList()), LegacyMachines.parse(machinesJson), 3, publicOf)
        assertEquals(MigrationVerdict.Migratable, report.verdict)
        assertEquals(1, report.liveMachines)
        assertEquals(1, report.machinesWithToken)
        assertEquals("090909090909", report.publicKeyPrefix)
        assertFalse(report.secureKeys.any { it.contains("m1") })
        assertFalse(report.toString().contains("secret-token"))
    }

    @Test
    fun missingKeystoreKeyWithPairedMachinesNeedsRepair() {
        val report = MigrationPlanner.report(LegacyRead.KeyMissing, LegacyMachines.parse(machinesJson), 1, publicOf)
        assertEquals(MigrationVerdict.RepairNeeded, report.verdict)
    }

    @Test
    fun emptyStoreWithoutMachinesHasNothingToMigrate() {
        val report = MigrationPlanner.report(LegacyRead.Empty, emptyList(), 0, publicOf)
        assertEquals(MigrationVerdict.NothingToMigrate, report.verdict)
    }

    @Test
    fun undecryptableEntriesMakeItPartial() {
        val values = mapOf(LegacyMachines.STATIC_KEY to staticKey, LegacyMachines.DEVICE_ID to "dev-1")
        val report = MigrationPlanner.report(LegacyRead.Ok(values, listOf("push.configs")), LegacyMachines.parse(machinesJson), 1, publicOf)
        assertEquals(MigrationVerdict.Partial, report.verdict)
    }
}

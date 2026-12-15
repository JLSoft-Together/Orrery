package dev.ccm.orrery.remote.feature.migration.di

import android.content.Context
import dev.ccm.orrery.remote.core.log.AppLog
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.feature.migration.data.FlutterLegacyCleaner
import dev.ccm.orrery.remote.feature.migration.data.FlutterSecureStoreReader
import dev.ccm.orrery.remote.feature.migration.data.LegacyMachinesFile
import dev.ccm.orrery.remote.feature.migration.data.PrefsTombstoneStore
import dev.ccm.orrery.remote.feature.migration.domain.MigrationOutcome
import dev.ccm.orrery.remote.feature.migration.domain.SecretMigrator
import dev.ccm.orrery.remote.feature.migration.domain.TombstoneStore
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext

class MigrationModule(
    private val migrator: SecretMigrator,
    private val tombstones: TombstoneStore,
    private val io: CoroutineDispatcher,
) {
    private val lock = Mutex()
    private val state = MutableStateFlow<MigrationOutcome?>(null)

    val outcome: StateFlow<MigrationOutcome?> = state.asStateFlow()

    val needsRepair: Boolean
        get() = state.value?.needsRepair == true

    suspend fun ensure(): MigrationOutcome = lock.withLock {
        state.value?.takeIf { !it.blocksBoot }?.let { return@withLock it }
        val result = withContext(io) { migrator.run() }
        AppLog.i(TAG, describe(result))
        state.value = result
        result
    }

    suspend fun ackRepair() = lock.withLock {
        withContext(io) {
            tombstones.read()?.takeIf { it.repair }?.let { tombstones.write(it.copy(repair = false)) }
        }
        state.value = state.value?.let { current ->
            when (current) {
                is MigrationOutcome.Failed -> current.copy(needsRepair = false)
                is MigrationOutcome.Skipped -> current.copy(tombstone = current.tombstone.copy(repair = false))
                else -> current
            }
        }
    }

    companion object {
        private const val TAG = "migration"

        fun create(context: Context, target: SecureKv, clock: AppClock, io: CoroutineDispatcher): MigrationModule {
            val app = context.applicationContext
            val tombstones = PrefsTombstoneStore(app)
            val migrator = SecretMigrator(
                legacy = FlutterSecureStoreReader(app),
                cleaner = FlutterLegacyCleaner(app),
                tombstones = tombstones,
                target = target,
                machines = LegacyMachinesFile(app),
                clock = clock,
            )
            return MigrationModule(migrator, tombstones, io)
        }

        fun describe(outcome: MigrationOutcome): String = when (outcome) {
            is MigrationOutcome.Skipped -> "skipped state=${outcome.tombstone.state} repair=${outcome.tombstone.repair}"
            MigrationOutcome.Fresh -> "nothing to migrate"
            is MigrationOutcome.Migrated -> "migrated written=${outcome.written} kept=${outcome.kept} legacyDeleted=${outcome.legacyDeleted}"
            is MigrationOutcome.Retry -> "retry reason=${outcome.reason} attempt=${outcome.attempt}"
            is MigrationOutcome.Failed -> "failed reason=${outcome.reason} repair=${outcome.needsRepair}"
        }
    }
}

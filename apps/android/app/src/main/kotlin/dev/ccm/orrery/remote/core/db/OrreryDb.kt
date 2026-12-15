package dev.ccm.orrery.remote.core.db

import android.content.Context
import androidx.room.ColumnInfo
import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.Room
import androidx.room.RoomDatabase
import androidx.room.Upsert
import androidx.room.migration.Migration

@Entity(tableName = "machine_cache")
data class MachineCacheEntity(
    @PrimaryKey @ColumnInfo(name = "machine_id") val machineId: String,
    @ColumnInfo(name = "json") val json: String,
    @ColumnInfo(name = "saved_at") val savedAt: Long,
)

@Dao
interface MachineCacheDao {
    @Query("SELECT json FROM machine_cache WHERE machine_id = :machineId")
    suspend fun json(machineId: String): String?

    @Upsert
    suspend fun upsert(entity: MachineCacheEntity)

    @Query("DELETE FROM machine_cache WHERE machine_id = :machineId")
    suspend fun delete(machineId: String)
}

@Database(entities = [MachineCacheEntity::class, ChatDraftEntity::class, OutboxEntity::class], version = OrreryDb.VERSION, exportSchema = true)
abstract class OrreryDb : RoomDatabase() {
    abstract fun machineCache(): MachineCacheDao

    abstract fun chatDrafts(): ChatDraftDao

    abstract fun outbox(): OutboxDao

    companion object {
        const val VERSION = 3
        const val FILE = "orrery.db"

        val MIGRATIONS: Array<Migration> = arrayOf(MIGRATION_1_2, MIGRATION_2_3)

        fun open(context: Context): OrreryDb =
            Room.databaseBuilder(context.applicationContext, OrreryDb::class.java, FILE)
                .addMigrations(*MIGRATIONS)
                .build()
    }
}

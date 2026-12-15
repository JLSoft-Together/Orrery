package dev.ccm.orrery.remote.core.db

import androidx.room.ColumnInfo
import androidx.room.Dao
import androidx.room.Entity
import androidx.room.Index
import androidx.room.Insert
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.migration.Migration
import androidx.sqlite.db.SupportSQLiteDatabase
import kotlinx.coroutines.flow.Flow

@Entity(tableName = "outbox", indices = [Index(value = ["machine_id", "pane_key"])])
data class OutboxEntity(
    @PrimaryKey(autoGenerate = true) @ColumnInfo(name = "id") val id: Long = 0,
    @ColumnInfo(name = "machine_id") val machineId: String,
    @ColumnInfo(name = "pane_key") val paneKey: String,
    @ColumnInfo(name = "marker") val marker: Long,
    @ColumnInfo(name = "text") val text: String,
    @ColumnInfo(name = "created_at") val createdAt: Long,
    @ColumnInfo(name = "state") val state: Int,
)

@Dao
interface OutboxDao {
    @Insert
    suspend fun insert(entity: OutboxEntity): Long

    @Query("SELECT * FROM outbox WHERE machine_id = :machineId ORDER BY created_at ASC, id ASC")
    fun observeMachine(machineId: String): Flow<List<OutboxEntity>>

    @Query("SELECT * FROM outbox WHERE machine_id = :machineId AND pane_key = :paneKey ORDER BY created_at ASC, id ASC")
    fun observePane(machineId: String, paneKey: String): Flow<List<OutboxEntity>>

    @Query("SELECT DISTINCT machine_id FROM outbox")
    fun observeMachines(): Flow<List<String>>

    @Query("SELECT COUNT(*) FROM outbox WHERE machine_id = :machineId AND pane_key = :paneKey")
    suspend fun count(machineId: String, paneKey: String): Int

    @Query("SELECT * FROM outbox WHERE id = :id")
    suspend fun find(id: Long): OutboxEntity?

    @Query("UPDATE outbox SET state = :state WHERE id = :id")
    suspend fun setState(id: Long, state: Int)

    @Query("DELETE FROM outbox WHERE id = :id")
    suspend fun delete(id: Long)

    @Query("DELETE FROM outbox WHERE created_at < :before")
    suspend fun deleteOlderThan(before: Long)
}

val MIGRATION_2_3 = object : Migration(2, 3) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL(
            "CREATE TABLE IF NOT EXISTS `outbox` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, `machine_id` TEXT NOT NULL, " +
                "`pane_key` TEXT NOT NULL, `marker` INTEGER NOT NULL, `text` TEXT NOT NULL, `created_at` INTEGER NOT NULL, `state` INTEGER NOT NULL)",
        )
        db.execSQL("CREATE INDEX IF NOT EXISTS `index_outbox_machine_id_pane_key` ON `outbox` (`machine_id`, `pane_key`)")
    }
}

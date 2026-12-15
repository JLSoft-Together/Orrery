package dev.ccm.orrery.remote.core.db

import androidx.room.ColumnInfo
import androidx.room.Dao
import androidx.room.Entity
import androidx.room.Query
import androidx.room.Upsert
import androidx.sqlite.db.SupportSQLiteDatabase
import androidx.room.migration.Migration

@Entity(tableName = "chat_draft", primaryKeys = ["machine_id", "pane_key"])
data class ChatDraftEntity(
    @ColumnInfo(name = "machine_id") val machineId: String,
    @ColumnInfo(name = "pane_key") val paneKey: String,
    @ColumnInfo(name = "text") val text: String,
    @ColumnInfo(name = "updated_at") val updatedAt: Long,
)

@Dao
interface ChatDraftDao {
    @Query("SELECT text FROM chat_draft WHERE machine_id = :machineId AND pane_key = :paneKey")
    suspend fun text(machineId: String, paneKey: String): String?

    @Upsert
    suspend fun upsert(entity: ChatDraftEntity)

    @Query("DELETE FROM chat_draft WHERE machine_id = :machineId AND pane_key = :paneKey")
    suspend fun delete(machineId: String, paneKey: String)

    @Query("DELETE FROM chat_draft WHERE updated_at < :before")
    suspend fun deleteOlderThan(before: Long)
}

val MIGRATION_1_2 = object : Migration(1, 2) {
    override fun migrate(db: SupportSQLiteDatabase) {
        db.execSQL(
            "CREATE TABLE IF NOT EXISTS `chat_draft` (`machine_id` TEXT NOT NULL, `pane_key` TEXT NOT NULL, " +
                "`text` TEXT NOT NULL, `updated_at` INTEGER NOT NULL, PRIMARY KEY(`machine_id`, `pane_key`))",
        )
    }
}

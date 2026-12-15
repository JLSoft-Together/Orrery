package dev.ccm.orrery.remote.feature.outbox

import android.content.ContentValues
import android.database.sqlite.SQLiteDatabase
import androidx.room.Room
import dev.ccm.orrery.remote.core.db.MIGRATION_1_2
import dev.ccm.orrery.remote.core.db.MIGRATION_2_3
import dev.ccm.orrery.remote.core.db.OrreryDb
import dev.ccm.orrery.remote.feature.outbox.data.RoomOutboxStore
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class OutboxMigrationTest {
    private val context = RuntimeEnvironment.getApplication()

    private fun createVersion2(name: String) {
        val file = context.getDatabasePath(name)
        file.parentFile?.mkdirs()
        val raw = SQLiteDatabase.openOrCreateDatabase(file, null)
        raw.execSQL("CREATE TABLE IF NOT EXISTS `machine_cache` (`machine_id` TEXT NOT NULL, `json` TEXT NOT NULL, `saved_at` INTEGER NOT NULL, PRIMARY KEY(`machine_id`))")
        raw.execSQL(
            "CREATE TABLE IF NOT EXISTS `chat_draft` (`machine_id` TEXT NOT NULL, `pane_key` TEXT NOT NULL, `text` TEXT NOT NULL, " +
                "`updated_at` INTEGER NOT NULL, PRIMARY KEY(`machine_id`, `pane_key`))",
        )
        raw.execSQL("CREATE TABLE IF NOT EXISTS room_master_table (id INTEGER PRIMARY KEY,identity_hash TEXT)")
        raw.insert("machine_cache", null, ContentValues().apply { put("machine_id", "m1"); put("json", "{}"); put("saved_at", 1) })
        raw.insert("chat_draft", null, ContentValues().apply { put("machine_id", "m1"); put("pane_key", "p"); put("text", "draft"); put("updated_at", 2) })
        raw.version = 2
        raw.close()
    }

    @Test
    fun upgradeFromTwoKeepsOldRowsAndCreatesAWorkingOutbox() = runBlocking {
        val name = "migrate-2-3.db"
        createVersion2(name)
        val db = Room.databaseBuilder(context, OrreryDb::class.java, name)
            .addMigrations(MIGRATION_1_2, MIGRATION_2_3)
            .allowMainThreadQueries()
            .build()
        try {
            assertEquals("{}", db.machineCache().json("m1"))
            assertEquals("draft", db.chatDrafts().text("m1", "p"))
            val store = RoomOutboxStore { db.outbox() }
            store.add("m1", "p", 3, "queued", 10)
            assertEquals(listOf("queued"), store.observePane("m1", "p").first().map { it.text })
            assertEquals(3, OrreryDb.VERSION)
        } finally {
            db.close()
        }
    }

    @Test
    fun migrationSqlMatchesTheExportedSchema() {
        val schema = java.io.File(System.getProperty("user.dir"), "schemas/dev.ccm.orrery.remote.core.db.OrreryDb/3.json").readText()
        assert(schema.contains("CREATE TABLE IF NOT EXISTS `\${TABLE_NAME}` (`id` INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, `machine_id` TEXT NOT NULL, `pane_key` TEXT NOT NULL, `marker` INTEGER NOT NULL, `text` TEXT NOT NULL, `created_at` INTEGER NOT NULL, `state` INTEGER NOT NULL)"))
        assert(schema.contains("CREATE INDEX IF NOT EXISTS `index_outbox_machine_id_pane_key` ON `\${TABLE_NAME}` (`machine_id`, `pane_key`)"))
    }
}

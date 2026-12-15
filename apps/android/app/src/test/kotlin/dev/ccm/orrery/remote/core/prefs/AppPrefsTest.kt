package dev.ccm.orrery.remote.core.prefs

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import dev.ccm.orrery.remote.core.theme.ThemeChoice
import java.nio.file.Files
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.test.runTest
import org.junit.Assert.assertEquals
import org.junit.Test

class AppPrefsTest {
    @Test
    fun defaultsThenPersistsThemeAndTextScale() = runTest {
        val dir = Files.createTempDirectory("prefs").toFile()
        try {
            val prefs = AppPrefs(PreferenceDataStoreFactory.create(scope = backgroundScope) { dir.resolve("app_prefs.preferences_pb") })
            assertEquals(ThemeChoice.System, prefs.theme.first())
            assertEquals(1f, prefs.textScale.first())
            prefs.setTheme(ThemeChoice.Dark)
            prefs.setTextScale(9f)
            assertEquals(ThemeChoice.Dark, prefs.theme.first())
            assertEquals(AppPrefs.MAX_TEXT_SCALE, prefs.textScale.first())
        } finally {
            dir.deleteRecursively()
        }
    }

    @Test
    fun parsesUnknownThemeAsSystemAndClampsScale() {
        assertEquals(ThemeChoice.Light, AppPrefs.parseTheme("light"))
        assertEquals(ThemeChoice.System, AppPrefs.parseTheme("galaxy"))
        assertEquals(ThemeChoice.System, AppPrefs.parseTheme(null))
        assertEquals(AppPrefs.MIN_TEXT_SCALE, AppPrefs.clampTextScale(0.1f))
        assertEquals(1f, AppPrefs.clampTextScale(Float.NaN))
    }
}

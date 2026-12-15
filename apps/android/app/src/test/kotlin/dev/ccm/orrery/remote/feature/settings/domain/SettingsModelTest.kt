package dev.ccm.orrery.remote.feature.settings.domain

import dev.ccm.orrery.remote.core.theme.ThemeChoice
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SettingsModelTest {
    @Test
    fun explicitThemeWinsOverDesktop() {
        assertEquals(ThemeChoice.Light, resolveTheme("light", true, "dark"))
        assertEquals(ThemeChoice.Dark, resolveTheme("dark", false, "light"))
        assertEquals(ThemeChoice.System, resolveTheme("system", true, "dark"))
    }

    @Test
    fun autoThemeFollowsDesktopOnlyWhenAsked() {
        assertEquals(ThemeChoice.Dark, resolveTheme("auto", true, "dark"))
        assertEquals(ThemeChoice.Light, resolveTheme("auto", true, "light"))
        assertEquals(ThemeChoice.System, resolveTheme("auto", true, "galaxy"))
        assertEquals(ThemeChoice.System, resolveTheme("auto", true, null))
        assertEquals(ThemeChoice.System, resolveTheme("auto", false, "dark"))
    }

    @Test
    fun languagePickBeatsDesktopLocale() {
        assertEquals("vi", resolveLanguage("vi", true, "en-US"))
        assertEquals("en", resolveLanguage("en", false, null))
        assertNull(resolveLanguage("fr", false, null))
    }

    @Test
    fun autoLanguageFollowsDesktopLocaleCode() {
        assertEquals("vi", resolveLanguage("auto", true, "vi_VN"))
        assertEquals("en", resolveLanguage("auto", true, "EN-gb"))
        assertNull(resolveLanguage("auto", true, "fr-FR"))
        assertNull(resolveLanguage("auto", true, ""))
        assertNull(resolveLanguage("auto", false, "vi"))
    }

    @Test
    fun scaleSnapsToTheNearestStep() {
        assertEquals(1, nearestScaleIndex(1f))
        assertEquals(0, nearestScaleIndex(0.5f))
        assertEquals(3, nearestScaleIndex(2f))
        assertEquals(2, nearestScaleIndex(1.18f))
    }

    @Test
    fun appearanceCombinesAllThree() {
        val a = resolveAppearance(LookPrefs("auto", "auto", true, 1.15f), DesktopLook("dark", "vi"))
        assertEquals(ThemeChoice.Dark, a.theme)
        assertEquals("vi", a.language)
        assertEquals(1.15f, a.textScale)
    }
}

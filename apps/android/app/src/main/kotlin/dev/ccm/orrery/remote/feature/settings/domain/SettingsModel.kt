package dev.ccm.orrery.remote.feature.settings.domain

import dev.ccm.orrery.remote.core.theme.ThemeChoice
import dev.ccm.orrery.remote.feature.settings.api.Appearance
import dev.ccm.orrery.remote.remote.link.LinkState
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlinx.coroutines.flow.Flow

data class LookPrefs(
    val theme: String = "auto",
    val language: String = "auto",
    val followDesktop: Boolean = false,
    val textScale: Float = 1f,
)

data class DesktopLook(val themeMode: String? = null, val locale: String? = null)

data class PairedRow(
    val id: String,
    val name: String,
    val link: LinkState,
    val role: DeviceRole?,
    val revoked: Boolean,
    val current: Boolean,
)

interface SettingsSource {
    val look: Flow<LookPrefs>

    val desktop: Flow<DesktopLook>

    fun machines(current: String): Flow<List<PairedRow>>

    fun setTheme(value: String)

    fun setLanguage(value: String)

    fun setFollowDesktop(value: Boolean)

    suspend fun setTextScale(value: Float)

    suspend fun forget(id: String)
}

val THEME_CHOICES = listOf("auto", "system", "light", "dark")
val LANGUAGE_CHOICES = listOf("auto", "vi", "en")
val TEXT_SCALE_STEPS = listOf(0.85f, 1f, 1.15f, 1.3f)

fun nearestScaleIndex(scale: Float): Int =
    TEXT_SCALE_STEPS.indices.minByOrNull { kotlin.math.abs(TEXT_SCALE_STEPS[it] - scale) } ?: 1

fun themeOf(mode: String?): ThemeChoice = when (mode) {
    "dark" -> ThemeChoice.Dark
    "light" -> ThemeChoice.Light
    else -> ThemeChoice.System
}

fun resolveTheme(pick: String, followDesktop: Boolean, desktopMode: String?): ThemeChoice = when (pick) {
    "system" -> ThemeChoice.System
    "light" -> ThemeChoice.Light
    "dark" -> ThemeChoice.Dark
    else -> if (followDesktop) themeOf(desktopMode) else ThemeChoice.System
}

fun localeCode(raw: String?): String? {
    if (raw.isNullOrEmpty()) return null
    val code = raw.split('-', '_').first().lowercase()
    return if (code == "vi" || code == "en") code else null
}

fun resolveLanguage(pick: String, followDesktop: Boolean, desktopLocale: String?): String? = when {
    pick != "auto" -> if (pick == "vi" || pick == "en") pick else null
    followDesktop -> localeCode(desktopLocale)
    else -> null
}

fun resolveAppearance(look: LookPrefs, desktop: DesktopLook): Appearance = Appearance(
    theme = resolveTheme(look.theme, look.followDesktop, desktop.themeMode),
    textScale = look.textScale,
    language = resolveLanguage(look.language, look.followDesktop, desktop.locale),
)

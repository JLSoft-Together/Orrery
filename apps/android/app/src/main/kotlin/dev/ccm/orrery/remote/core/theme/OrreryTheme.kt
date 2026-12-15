package dev.ccm.orrery.remote.core.theme

import android.provider.Settings
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalContext

val LocalOrreryColors = staticCompositionLocalOf { OrreryColors.Dark }
val LocalOrreryShape = staticCompositionLocalOf { OrreryShape() }
val LocalOrreryMotion = staticCompositionLocalOf { OrreryMotion() }
val LocalOrrerySpacing = staticCompositionLocalOf { OrrerySpacing() }
val LocalOrreryType = staticCompositionLocalOf { OrreryType.from(OrreryColors.Dark) }

object Orrery {
    val colors: OrreryColors
        @Composable @ReadOnlyComposable get() = LocalOrreryColors.current
    val shape: OrreryShape
        @Composable @ReadOnlyComposable get() = LocalOrreryShape.current
    val motion: OrreryMotion
        @Composable @ReadOnlyComposable get() = LocalOrreryMotion.current
    val spacing: OrrerySpacing
        @Composable @ReadOnlyComposable get() = LocalOrrerySpacing.current
    val type: OrreryType
        @Composable @ReadOnlyComposable get() = LocalOrreryType.current
}

fun OrreryColors.toMaterial(): ColorScheme {
    val base = if (isDark) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = accent,
        onPrimary = onAccent,
        primaryContainer = selection,
        onPrimaryContainer = accentInk,
        secondary = info,
        background = canvas,
        onBackground = ink,
        surface = canvas,
        onSurface = ink,
        surfaceVariant = raised,
        onSurfaceVariant = inkMuted,
        surfaceContainerLowest = canvas,
        surfaceContainerLow = surface,
        surfaceContainer = control,
        surfaceContainerHigh = raised,
        surfaceContainerHighest = raised,
        outline = lineStrong,
        outlineVariant = line,
        error = error,
        scrim = scrim,
    )
}

fun resolveColors(choice: ThemeChoice, systemDark: Boolean): OrreryColors = when (choice) {
    ThemeChoice.Light -> OrreryColors.Light
    ThemeChoice.Dark -> OrreryColors.Dark
    ThemeChoice.System -> if (systemDark) OrreryColors.Dark else OrreryColors.Light
}

@Composable
fun OrreryTheme(choice: ThemeChoice = ThemeChoice.System, content: @Composable () -> Unit) {
    OrreryTheme(darkTheme = resolveColors(choice, isSystemInDarkTheme()).isDark, content = content)
}

@Composable
fun OrreryTheme(darkTheme: Boolean, content: @Composable () -> Unit) {
    val colors = if (darkTheme) OrreryColors.Dark else OrreryColors.Light
    val type = remember(darkTheme) { OrreryType.from(colors) }
    val material = remember(darkTheme) { colors.toMaterial() }
    val materialType = remember(darkTheme) { type.toMaterial() }
    val context = LocalContext.current
    val reduced = remember(context) {
        Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    }
    val motion = remember(reduced) { OrreryMotion(reduced = reduced) }
    CompositionLocalProvider(
        LocalOrreryColors provides colors,
        LocalOrreryShape provides OrreryShape(),
        LocalOrreryMotion provides motion,
        LocalOrrerySpacing provides OrrerySpacing(),
        LocalOrreryType provides type,
    ) {
        MaterialTheme(colorScheme = material, typography = materialType, content = content)
    }
}

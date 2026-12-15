package dev.ccm.orrery.remote.core.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf

val LocalOrreryColors = staticCompositionLocalOf { OrreryColors.Dark }
val LocalOrreryShape = staticCompositionLocalOf { OrreryShape() }
val LocalOrreryMotion = staticCompositionLocalOf { OrreryMotion() }

object Orrery {
    val colors: OrreryColors
        @Composable @ReadOnlyComposable get() = LocalOrreryColors.current
    val shape: OrreryShape
        @Composable @ReadOnlyComposable get() = LocalOrreryShape.current
    val motion: OrreryMotion
        @Composable @ReadOnlyComposable get() = LocalOrreryMotion.current
}

fun OrreryColors.toMaterial(): ColorScheme {
    val base = if (isDark) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = accent,
        onPrimary = onAccent,
        secondary = info,
        background = canvas,
        onBackground = ink,
        surface = surface,
        onSurface = ink,
        surfaceVariant = raised,
        onSurfaceVariant = inkMuted,
        surfaceContainer = raised,
        surfaceContainerHigh = control,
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
    val colors = resolveColors(choice, isSystemInDarkTheme())
    CompositionLocalProvider(
        LocalOrreryColors provides colors,
        LocalOrreryShape provides OrreryShape(),
        LocalOrreryMotion provides OrreryMotion(),
    ) {
        MaterialTheme(colorScheme = colors.toMaterial(), content = content)
    }
}

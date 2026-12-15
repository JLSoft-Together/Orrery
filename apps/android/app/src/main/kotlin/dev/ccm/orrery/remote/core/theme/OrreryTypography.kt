package dev.ccm.orrery.remote.core.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.runtime.Immutable
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

@Immutable
data class OrreryType(
    val headline: TextStyle,
    val title: TextStyle,
    val titleSmall: TextStyle,
    val body: TextStyle,
    val bodyStrong: TextStyle,
    val caption: TextStyle,
    val label: TextStyle,
    val button: TextStyle,
    val chip: TextStyle,
    val section: TextStyle,
    val mono: TextStyle,
) {
    companion object {
        private fun style(color: Color, size: Int, line: Int, weight: FontWeight = FontWeight.Normal, spacing: TextUnit = TextUnit.Unspecified) =
            TextStyle(
                color = color,
                fontSize = size.sp,
                lineHeight = line.sp,
                fontWeight = weight,
                letterSpacing = spacing,
                lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None),
            )

        fun from(colors: OrreryColors): OrreryType = OrreryType(
            headline = style(colors.ink, 28, 34, FontWeight.SemiBold),
            title = style(colors.ink, 17, 24, FontWeight.SemiBold),
            titleSmall = style(colors.ink, 15, 20, FontWeight.SemiBold),
            body = style(colors.ink, 14, 20),
            bodyStrong = style(colors.ink, 14, 20, FontWeight.SemiBold),
            caption = style(colors.inkMuted, 12, 16),
            label = style(colors.inkMuted, 12, 16, FontWeight.SemiBold),
            button = style(colors.ink, 15, 20, FontWeight.SemiBold),
            chip = style(colors.ink, 12, 16, FontWeight.SemiBold),
            section = style(colors.inkFaint, 12, 16, FontWeight.SemiBold, 0.4.sp),
            mono = style(colors.ink, 13, 18).copy(fontFamily = FontFamily.Monospace),
        )
    }
}

fun OrreryType.toMaterial(): Typography = Typography(
    headlineMedium = headline,
    titleMedium = title,
    titleSmall = titleSmall,
    bodyLarge = body,
    bodyMedium = body,
    bodySmall = caption,
    labelLarge = button,
    labelMedium = label,
    labelSmall = label,
)

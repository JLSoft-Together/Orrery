package dev.ccm.orrery.remote.feature.terminal.ui

import android.content.res.Resources
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.fonts.Font
import android.os.Build
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import dev.ccm.orrery.remote.R
import android.graphics.fonts.FontFamily as NativeFamily

object TerminalFonts {
    @Volatile
    private var cached: Typeface? = null

    fun typeface(resources: Resources): Typeface {
        cached?.let { return it }
        val built = runCatching { build(resources) }.getOrNull() ?: resources.getFont(R.font.cascadia_mono_terminal)
        cached = built
        return built
    }

    private fun build(resources: Resources): Typeface {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) return resources.getFont(R.font.cascadia_mono_terminal)
        fun family(id: Int) = NativeFamily.Builder(Font.Builder(resources, id).build()).build()
        return Typeface.CustomFallbackBuilder(family(R.font.cascadia_mono_terminal))
            .addCustomFallback(family(R.font.noto_sans_symbols2_terminal))
            .addCustomFallback(family(R.font.noto_sans_symbols_terminal))
            .setSystemFallback("monospace")
            .build()
    }

    fun advanceRatio(typeface: Typeface): Float {
        val probe = Paint().apply {
            this.typeface = typeface
            textSize = 100f
        }
        return probe.measureText("M") / 100f
    }
}

@Composable
fun rememberTerminalTypeface(): Typeface {
    val resources = LocalContext.current.resources
    return remember(resources) { TerminalFonts.typeface(resources) }
}

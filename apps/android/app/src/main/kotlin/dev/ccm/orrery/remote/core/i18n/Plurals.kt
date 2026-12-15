package dev.ccm.orrery.remote.core.i18n

import android.content.res.Resources
import androidx.annotation.PluralsRes
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext

fun Resources.quantityText(@PluralsRes id: Int, count: Int, @StringRes zeroId: Int = 0, vararg args: Any): String {
    val values: Array<out Any> = if (args.isEmpty()) arrayOf(count) else args
    return if (count == 0 && zeroId != 0) getString(zeroId, *values) else getQuantityString(id, count, *values)
}

@Composable
fun quantityResource(@PluralsRes id: Int, count: Int, @StringRes zeroId: Int = 0, vararg args: Any): String =
    LocalContext.current.resources.quantityText(id, count, zeroId, *args)

package dev.ccm.orrery.remote.core.i18n

import android.content.res.Resources
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.platform.LocalContext

@Immutable
sealed interface UiText {
    data class Res(@StringRes val id: Int, val args: List<Any> = emptyList()) : UiText

    data class Plain(val value: String) : UiText
}

fun UiText.resolve(resources: Resources): String = when (this) {
    is UiText.Plain -> value
    is UiText.Res -> resources.getString(id, *Array(args.size) { index -> (args[index] as? UiText)?.resolve(resources) ?: args[index] })
}

@Composable
fun UiText.asString(): String = resolve(LocalContext.current.resources)

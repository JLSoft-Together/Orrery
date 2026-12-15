package dev.ccm.orrery.remote.core.kit

import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

private const val IME_RAISE_DELAY_MILLIS = 60L

fun Modifier.raiseImeOnTap(enabled: Boolean = true): Modifier = if (!enabled) this else composed {
    val keyboard = LocalSoftwareKeyboardController.current
    val scope = rememberCoroutineScope()
    pointerInput(keyboard) {
        awaitEachGesture {
            awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
            val up = waitForUpOrCancellation(PointerEventPass.Initial)
            if (up != null) {
                scope.launch {
                    delay(IME_RAISE_DELAY_MILLIS)
                    keyboard?.show()
                }
            }
        }
    }
}

object FieldText {
    fun isBlankChar(c: Char): Boolean = c == ' ' || c == ' ' || c == '​' || c == '﻿' || c == '\t'

    fun dropLeadingBlank(previous: String, next: String): String =
        if (previous.isEmpty() && next.isNotEmpty() && isBlankChar(next[0])) next.dropWhile(::isBlankChar) else next

    fun dropLeadingBlank(previous: TextFieldValue, next: TextFieldValue): TextFieldValue {
        val text = dropLeadingBlank(previous.text, next.text)
        if (text == next.text) return next
        val cut = next.text.length - text.length
        return TextFieldValue(
            text = text,
            selection = TextRange((next.selection.start - cut).coerceAtLeast(0), (next.selection.end - cut).coerceAtLeast(0)),
            composition = next.composition?.let {
                val s = (it.start - cut).coerceAtLeast(0)
                val e = (it.end - cut).coerceAtLeast(0)
                if (e > s) TextRange(s, e) else null
            },
        )
    }
}

package dev.ccm.orrery.remote.feature.terminal.ui

import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isAltPressed
import androidx.compose.ui.input.key.isCtrlPressed
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.input.key.utf16CodePoint
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.feature.terminal.domain.ImeDiff
import dev.ccm.orrery.remote.feature.terminal.domain.StickyMods
import dev.ccm.orrery.remote.feature.terminal.domain.TermKey
import kotlinx.coroutines.delay

private const val IME_RETRY_MILLIS = 120L

private val SENTINEL_VALUE = TextFieldValue(ImeDiff.SENTINEL, TextRange(ImeDiff.SENTINEL.length))

private val HARD_KEYS = mapOf(
    Key.DirectionUp to TermKey.Up,
    Key.DirectionDown to TermKey.Down,
    Key.DirectionLeft to TermKey.Left,
    Key.DirectionRight to TermKey.Right,
    Key.Escape to TermKey.Escape,
    Key.Tab to TermKey.Tab,
    Key.MoveHome to TermKey.Home,
    Key.MoveEnd to TermKey.End,
    Key.PageUp to TermKey.PageUp,
    Key.PageDown to TermKey.PageDown,
    Key.Delete to TermKey.Delete,
)

@Composable
fun DirectInput(
    active: Boolean,
    enabled: Boolean,
    onText: (String) -> Unit,
    onKey: (TermKey, Boolean, Boolean, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    var value by remember { mutableStateOf(SENTINEL_VALUE) }
    var base by remember { mutableStateOf(ImeDiff.SENTINEL) }
    val focus = remember { FocusRequester() }
    val keyboard = LocalSoftwareKeyboardController.current
    val focusManager = LocalFocusManager.current
    var wasActive by remember { mutableStateOf(false) }
    LaunchedEffect(active) {
        if (active) {
            wasActive = true
            focus.requestFocus()
            keyboard?.show()
            delay(IME_RETRY_MILLIS)
            keyboard?.show()
        } else if (wasActive) {
            wasActive = false
            focusManager.clearFocus()
        }
    }
    BasicTextField(
        value = value,
        onValueChange = { next ->
            if (!enabled) {
                base = ImeDiff.SENTINEL
                value = SENTINEL_VALUE
                return@BasicTextField
            }
            val bytes = ImeDiff.diff(base, next.text, next.composition != null)
            if (bytes == null) {
                value = next
                return@BasicTextField
            }
            if (bytes.isNotEmpty()) onText(bytes)
            if (ImeDiff.needsReset(next.text)) {
                base = ImeDiff.SENTINEL
                value = SENTINEL_VALUE
            } else {
                base = next.text
                value = next
            }
        },
        modifier = modifier
            .size(1.dp)
            .alpha(0f)
            .focusRequester(focus)
            .testTag("direct-input")
            .onPreviewKeyEvent { event ->
                if (!enabled || event.type != KeyEventType.KeyDown) return@onPreviewKeyEvent false
                val mapped = HARD_KEYS[event.key]
                if (mapped != null) {
                    onKey(mapped, event.isShiftPressed, event.isCtrlPressed, event.isAltPressed)
                    return@onPreviewKeyEvent true
                }
                if (event.isCtrlPressed) {
                    val cp = event.utf16CodePoint
                    if (cp > 0) {
                        onText(StickyMods.controlChar(String(Character.toChars(cp))))
                        return@onPreviewKeyEvent true
                    }
                }
                false
            },
        keyboardOptions = KeyboardOptions(autoCorrectEnabled = false, keyboardType = KeyboardType.Text, imeAction = ImeAction.None),
        singleLine = false,
    )
}

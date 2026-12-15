package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun NameDialog(
    title: String,
    initial: String,
    maxLength: Int,
    hint: String,
    onSubmit: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    val colors = Orrery.colors
    var text by remember { mutableStateOf(initial) }
    val focus = remember { FocusRequester() }
    LaunchedEffect(Unit) { focus.requestFocus() }
    val submit = { onSubmit(text.trim()) }
    OrreryDialog(
        onDismiss = onDismiss,
        title = title,
        content = {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it.take(maxLength) },
                modifier = Modifier.fillMaxWidth().focusRequester(focus).testTag("rename-field"),
                singleLine = true,
                textStyle = Orrery.type.body,
                placeholder = { Text(hint, style = Orrery.type.body.copy(color = colors.inkFaint)) },
                supportingText = { Text("${text.length}/$maxLength", style = Orrery.type.caption) },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { submit() }),
                shape = RoundedCornerShape(Orrery.shape.control),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedContainerColor = colors.control,
                    unfocusedContainerColor = colors.control,
                    focusedBorderColor = colors.accent,
                    unfocusedBorderColor = colors.lineStrong,
                    cursorColor = colors.accent,
                ),
            )
        },
    ) {
        OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false, modifier = Modifier.testTag("rename-cancel"))
        OrreryButton(label = stringResource(R.string.save), onClick = submit, expand = false, modifier = Modifier.testTag("rename-save"))
    }
}

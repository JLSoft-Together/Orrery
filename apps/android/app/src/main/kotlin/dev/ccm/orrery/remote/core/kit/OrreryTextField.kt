package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextFieldColors
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.TextFieldValue
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
private fun orreryFieldColors(): TextFieldColors {
    val c = Orrery.colors
    return OutlinedTextFieldDefaults.colors(
        focusedContainerColor = c.control,
        unfocusedContainerColor = c.control,
        errorContainerColor = c.control,
        focusedBorderColor = c.accent,
        unfocusedBorderColor = c.lineStrong,
        errorBorderColor = c.error,
        cursorColor = c.accent,
        errorCursorColor = c.error,
        focusedTextColor = c.ink,
        unfocusedTextColor = c.ink,
        errorTextColor = c.ink,
        focusedPlaceholderColor = c.inkFaint,
        unfocusedPlaceholderColor = c.inkFaint,
        focusedLeadingIconColor = c.inkMuted,
        unfocusedLeadingIconColor = c.inkMuted,
    )
}

@Composable
fun OrreryTextField(
    value: String,
    onValueChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String? = null,
    label: String? = null,
    error: String? = null,
    singleLine: Boolean = true,
    enabled: Boolean = true,
    maxLines: Int = Int.MAX_VALUE,
    imeAction: ImeAction = ImeAction.Done,
    onImeAction: (() -> Unit)? = null,
    leading: (@Composable () -> Unit)? = null,
    trailing: (@Composable () -> Unit)? = null,
) {
    val t = Orrery.type
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    OutlinedTextField(
        value = value,
        onValueChange = { onValueChange(FieldText.dropLeadingBlank(value, it)) },
        modifier = modifier.fillMaxWidth().raiseImeOnTap(enabled),
        enabled = enabled,
        singleLine = singleLine,
        maxLines = if (singleLine) 1 else maxLines,
        isError = error != null,
        textStyle = t.body,
        label = label?.let { { Text(it, style = t.caption) } },
        placeholder = placeholder?.let { { Text(it, style = t.body) } },
        supportingText = error?.let { { Text(it, style = t.caption) } },
        leadingIcon = leading,
        trailingIcon = trailing,
        keyboardOptions = KeyboardOptions(imeAction = imeAction),
        keyboardActions = KeyboardActions(onAny = { onImeAction?.invoke() }),
        shape = form,
        colors = orreryFieldColors(),
    )
}

@Composable
fun OrreryTextField(
    value: TextFieldValue,
    onValueChange: (TextFieldValue) -> Unit,
    modifier: Modifier = Modifier,
    placeholder: String? = null,
    label: String? = null,
    error: String? = null,
    singleLine: Boolean = true,
    enabled: Boolean = true,
    maxLines: Int = Int.MAX_VALUE,
    imeAction: ImeAction = ImeAction.Done,
) {
    val t = Orrery.type
    val radius = Orrery.shape.control
    val form = remember(radius) { RoundedCornerShape(radius) }
    OutlinedTextField(
        value = value,
        onValueChange = { onValueChange(FieldText.dropLeadingBlank(value, it)) },
        modifier = modifier.fillMaxWidth().raiseImeOnTap(enabled),
        enabled = enabled,
        singleLine = singleLine,
        maxLines = if (singleLine) 1 else maxLines,
        isError = error != null,
        textStyle = t.body,
        label = label?.let { { Text(it, style = t.caption) } },
        placeholder = placeholder?.let { { Text(it, style = t.body) } },
        supportingText = error?.let { { Text(it, style = t.caption) } },
        keyboardOptions = KeyboardOptions(imeAction = imeAction),
        shape = form,
        colors = orreryFieldColors(),
    )
}

@Composable
fun OrrerySearchField(
    value: String,
    onValueChange: (String) -> Unit,
    placeholder: String,
    clearDescription: String,
    modifier: Modifier = Modifier,
    onSearch: (() -> Unit)? = null,
) {
    OrreryTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = modifier,
        placeholder = placeholder,
        imeAction = ImeAction.Search,
        onImeAction = onSearch,
        leading = { Icon(Icons.Rounded.Search, contentDescription = null) },
        trailing = if (value.isEmpty()) null else {
            { OrreryIconButton(icon = Icons.Rounded.Close, contentDescription = clearDescription, onClick = { onValueChange("") }) }
        },
    )
}

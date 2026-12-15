package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.Stop
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.unit.dp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.OrreryFilterChip
import dev.ccm.orrery.remote.core.kit.OrreryRoundButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.kit.RoundTone
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.media.api.insertMediaPath
import dev.ccm.orrery.remote.feature.prompts.api.insertPromptText

const val COMPOSER_MAX = 2000
const val COMPOSER_LINES = 5

class ComposerSlots(
    val leading: (@Composable () -> Unit)? = null,
    val trailing: (@Composable () -> Unit)? = null,
    val strip: (@Composable () -> Unit)? = null,
    val pending: (@Composable (draft: ComposerDraft) -> Unit)? = null,
    val prompts: (@Composable (onInsert: (String) -> Boolean) -> Unit)? = null,
    val photo: (@Composable (onPath: (String) -> Unit) -> Unit)? = null,
    val mic: (@Composable (draft: ComposerDraft) -> Unit)? = null,
)

class ComposerDraft(val get: () -> String, val set: (String) -> Unit)

class ComposerActions(
    val onSubmit: (text: String, accepted: () -> Unit) -> Unit,
    val onStop: () -> Unit,
    val onPlus: (() -> Unit)? = null,
)

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ChatComposer(
    hint: String,
    enabled: Boolean,
    working: Boolean,
    actions: ComposerActions,
    modifier: Modifier = Modifier,
    chips: List<String> = emptyList(),
    slots: ComposerSlots = ComposerSlots(),
    initial: String = "",
    restored: String? = null,
    onDraft: ((String) -> Unit)? = null,
) {
    var field by rememberSaveable(stateSaver = TextFieldValue.Saver) { mutableStateOf(TextFieldValue(initial)) }
    LaunchedEffect(restored) {
        if (restored != null && field.text.isEmpty()) field = TextFieldValue(restored, TextRange(restored.length))
    }
    if (onDraft != null) {
        LaunchedEffect(field.text) { onDraft(field.text) }
    }
    val text = field.text
    val hasText = text.isNotBlank()
    val stop = working && !hasText
    val canSend = enabled && hasText
    Column(
        modifier
            .fillMaxWidth()
            .background(Orrery.colors.surface)
            .navigationBarsPadding()
            .imePadding()
            .padding(start = 12.dp, end = 12.dp, top = 4.dp, bottom = 10.dp),
    ) {
        slots.strip?.invoke()
        slots.pending?.invoke(ComposerDraft({ field.text }, { value -> field = TextFieldValue(value, TextRange(value.length)) }))
        slots.prompts?.invoke { insert ->
            val next = insertPromptText(field.text, field.selection.min, field.selection.max, insert)
            if (next != null) field = TextFieldValue(next.text, TextRange(next.cursor))
            next != null
        }
        if (chips.isNotEmpty()) {
            FlowRow(
                modifier = Modifier.padding(start = 2.dp, end = 2.dp, bottom = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                for (chip in chips) {
                    OrreryFilterChip(
                        label = chip,
                        selected = false,
                        onClick = { if (enabled) actions.onSubmit(chip) {} },
                        modifier = Modifier.testTag("chat-chip-$chip"),
                    )
                }
            }
        }
        Row(verticalAlignment = Alignment.Bottom, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            actions.onPlus?.let { plus ->
                OrreryRoundButton(
                    icon = Icons.Rounded.Add,
                    contentDescription = stringResource(R.string.chat_plus),
                    onClick = plus,
                    modifier = Modifier.padding(bottom = 6.dp).testTag("chat-plus"),
                )
            }
            slots.leading?.invoke()
            slots.photo?.invoke { path ->
                val next = insertMediaPath(field.text, path)
                field = TextFieldValue(next, TextRange(next.length))
            }
            OrreryTextField(
                value = field,
                onValueChange = { field = if (it.text.length > COMPOSER_MAX) it.copy(text = it.text.take(COMPOSER_MAX), selection = TextRange(COMPOSER_MAX)) else it },
                modifier = Modifier.weight(1f).testTag("chat-input"),
                placeholder = hint,
                singleLine = false,
                maxLines = COMPOSER_LINES,
                enabled = enabled,
                imeAction = ImeAction.Default,
            )
            slots.mic?.invoke(ComposerDraft({ field.text }, { value -> field = TextFieldValue(value, TextRange(value.length)) }))
            slots.trailing?.invoke()
            if (stop) {
                OrreryRoundButton(
                    icon = Icons.Rounded.Stop,
                    contentDescription = stringResource(R.string.chat_stop),
                    onClick = if (enabled) actions.onStop else null,
                    tone = RoundTone.Ink,
                    modifier = Modifier.padding(bottom = 6.dp).testTag("chat-stop"),
                )
            } else {
                val submitted = text
                OrreryRoundButton(
                    icon = Icons.Rounded.ArrowUpward,
                    contentDescription = stringResource(R.string.chat_send),
                    onClick = if (canSend) ({ actions.onSubmit(submitted) { if (field.text == submitted) field = TextFieldValue("") } }) else null,
                    tone = RoundTone.Accent,
                    modifier = Modifier.padding(bottom = 6.dp).testTag("chat-send"),
                )
            }
        }
    }
}

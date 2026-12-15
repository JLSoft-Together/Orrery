package dev.ccm.orrery.remote.feature.viewers.ui.diff

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ButtonKind
import dev.ccm.orrery.remote.core.kit.OrreryBottomSheet
import dev.ccm.orrery.remote.core.kit.OrreryButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.diff.REVIEW_COMMENT_MAX
import dev.ccm.orrery.remote.feature.viewers.domain.diff.clipCode

@Composable
fun ReviewSheet(
    title: String,
    code: String,
    initial: String,
    onSave: (String) -> Unit,
    onRemove: () -> Unit,
    onDismiss: () -> Unit,
) {
    var text by remember { mutableStateOf(initial) }
    OrreryBottomSheet(onDismiss) {
        Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, bottom = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(title, style = Orrery.type.title)
            Text(
                text = clipCode(code),
                style = Orrery.type.mono.copy(fontSize = 12.5.sp, color = Orrery.colors.inkMuted),
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            OrreryTextField(
                value = text,
                onValueChange = { text = it.take(REVIEW_COMMENT_MAX) },
                placeholder = stringResource(R.string.review_hint),
                singleLine = false,
                maxLines = 4,
                modifier = Modifier.testTag("review-input"),
            )
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.End), verticalAlignment = Alignment.CenterVertically) {
                if (initial.isNotEmpty()) {
                    OrreryButton(label = stringResource(R.string.review_remove), onClick = onRemove, kind = ButtonKind.Danger, expand = false, modifier = Modifier.testTag("review-remove"))
                }
                OrreryButton(label = stringResource(R.string.cancel), onClick = onDismiss, kind = ButtonKind.Ghost, expand = false)
                OrreryButton(
                    label = stringResource(R.string.review_save),
                    onClick = if (text.isBlank()) null else ({ onSave(text.trim()) }),
                    expand = false,
                    modifier = Modifier.testTag("review-save"),
                )
            }
        }
    }
}

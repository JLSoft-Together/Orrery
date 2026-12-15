package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.theme.Orrery

const val LongTextChars = 140

fun isLongText(text: String): Boolean = text.length > LongTextChars

@Composable
fun ExpandableText(
    text: String,
    modifier: Modifier = Modifier,
    style: TextStyle = Orrery.type.body,
    collapsedLines: Int = 3,
) {
    var open by rememberSaveable(text) { mutableStateOf(false) }
    val long = isLongText(text)
    val expanded = open || !long
    Column(modifier) {
        Text(
            text = text,
            style = style,
            maxLines = if (expanded) Int.MAX_VALUE else collapsedLines,
            overflow = if (expanded) TextOverflow.Visible else TextOverflow.Ellipsis,
            modifier = Modifier.quietSize(Alignment.TopStart),
        )
        if (long) {
            Text(
                text = stringResource(if (open) R.string.all_inbox_less else R.string.all_inbox_more),
                style = Orrery.type.bodyStrong.copy(color = Orrery.colors.accentInk, fontSize = 13.sp),
                modifier = Modifier
                    .testTag("expand-text")
                    .clickable(interactionSource = MutableInteractionSource(), indication = null) { open = !open }
                    .padding(vertical = 6.dp),
            )
        }
    }
}

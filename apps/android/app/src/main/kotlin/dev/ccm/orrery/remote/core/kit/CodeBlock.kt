package dev.ccm.orrery.remote.core.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.theme.Orrery

@Composable
fun OrreryCodeBlock(
    code: String,
    modifier: Modifier = Modifier,
    lang: String? = null,
    copyLabel: String? = null,
    onCopy: (() -> Unit)? = null,
) {
    val colors = Orrery.colors
    val radius = Orrery.shape.card + 4.dp
    val form = remember(radius) { RoundedCornerShape(radius) }
    Column(
        modifier
            .fillMaxWidth()
            .clip(form)
            .background(colors.raised)
            .border(Orrery.shape.hairline, colors.line, form),
    ) {
        Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(text = lang.orEmpty(), style = Orrery.type.caption, modifier = Modifier.weight(1f))
            if (onCopy != null && copyLabel != null) {
                OrreryButton(label = copyLabel, onClick = onCopy, kind = ButtonKind.Ghost, expand = false)
            } else {
                Spacer(Modifier.height(if (lang == null) 12.dp else 24.dp))
            }
        }
        Text(
            text = code,
            style = Orrery.type.mono.copy(fontSize = 13.sp, lineHeight = 21.sp),
            softWrap = false,
            modifier = Modifier.horizontalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, bottom = 14.dp),
        )
    }
}

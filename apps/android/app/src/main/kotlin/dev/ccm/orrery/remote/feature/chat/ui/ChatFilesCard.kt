package dev.ccm.orrery.remote.feature.chat.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.quantityResource
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.chat.domain.ChatFile
import dev.ccm.orrery.remote.feature.chat.domain.ChatFiles

@Composable
fun FilesCard(item: ChatFiles, modifier: Modifier = Modifier, onOpen: ((ChatFile) -> Unit)? = null) {
    val colors = Orrery.colors
    val count = item.files.size + item.more
    Column(modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp)).background(colors.raised)) {
        Row(Modifier.fillMaxWidth().height(50.dp).padding(horizontal = 18.dp), verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.Outlined.Edit, contentDescription = null, modifier = Modifier.size(17.dp), tint = colors.inkMuted)
            Spacer(Modifier.width(8.dp))
            Text(text = quantityResource(R.plurals.chat_files_edited, count), style = Orrery.type.bodyStrong, modifier = Modifier.weight(1f))
            DiffStat(item.added, item.removed)
        }
        for (file in item.files) FileRow(file, if (file.outside || onOpen == null) null else ({ onOpen(file) }))
        if (item.more > 0) {
            Text(text = stringResource(R.string.chat_more_files, item.more), style = Orrery.type.caption, modifier = Modifier.padding(start = 18.dp, top = 10.dp, end = 18.dp, bottom = 12.dp))
        }
    }
}

@Composable
private fun FileRow(file: ChatFile, onTap: (() -> Unit)?) {
    val colors = Orrery.colors
    val lineColor = colors.line
    val mono = Orrery.type.mono
    val cut = file.path.lastIndexOf('/')
    val dir = if (cut < 0) "" else file.path.substring(0, cut + 1)
    val name = if (cut < 0) file.path else file.path.substring(cut + 1)
    val text = remember(file.path, colors, mono) {
        buildAnnotatedString {
            withStyle(SpanStyle(color = colors.inkMuted)) { append(dir) }
            append(name)
        }
    }
    Row(
        Modifier
            .fillMaxWidth()
            .then(if (onTap != null) Modifier.clickable(role = Role.Button, onClick = onTap) else Modifier)
            .drawBehind { drawLine(lineColor, Offset(0f, 0f), Offset(size.width, 0f), strokeWidth = 1.dp.toPx()) }
            .defaultMinSize(minHeight = 46.dp)
            .padding(start = 18.dp, end = 14.dp)
            .testTag("chat-file-${file.path}"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = text, style = mono.copy(fontSize = 13.sp), maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
        Spacer(Modifier.width(10.dp))
        DiffStat(file.add ?: 0, file.del ?: 0)
        Spacer(Modifier.width(6.dp))
        Icon(Icons.Rounded.ChevronRight, contentDescription = null, modifier = Modifier.size(18.dp), tint = if (onTap == null) colors.line else colors.inkMuted)
    }
}

@Composable
fun DiffStat(added: Int, removed: Int, modifier: Modifier = Modifier) {
    val colors = Orrery.colors
    val mono = Orrery.type.mono
    val text = remember(added, removed, colors, mono) {
        buildAnnotatedString {
            if (added > 0) withStyle(SpanStyle(color = colors.diffAdd)) { append("+$added") }
            if (added > 0 && removed > 0) append(" ")
            if (removed > 0) withStyle(SpanStyle(color = colors.diffDel)) { append("-$removed") }
        }
    }
    Text(text = text, style = mono.copy(fontSize = 12.5.sp), modifier = modifier)
}

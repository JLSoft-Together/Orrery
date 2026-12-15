package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.outlined.Article
import androidx.compose.material.icons.outlined.DataObject
import androidx.compose.material.icons.outlined.Image
import androidx.compose.material.icons.automirrored.outlined.InsertDriveFile
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Code
import androidx.compose.material.icons.rounded.Folder
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.ccm.orrery.remote.core.kit.PulseDot
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.DirEntry
import dev.ccm.orrery.remote.feature.viewers.domain.FileGlyph
import dev.ccm.orrery.remote.feature.viewers.domain.fileGlyph

fun glyphIcon(glyph: FileGlyph): ImageVector = when (glyph) {
    FileGlyph.Code -> Icons.Rounded.Code
    FileGlyph.Data -> Icons.Outlined.DataObject
    FileGlyph.Doc -> Icons.AutoMirrored.Outlined.Article
    FileGlyph.Image -> Icons.Outlined.Image
    FileGlyph.Plain -> Icons.AutoMirrored.Outlined.InsertDriveFile
}

@Composable
fun ExplorerRow(
    entry: DirEntry,
    depth: Int,
    expanded: Boolean,
    loading: Boolean,
    mark: String?,
    dirty: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val colors = Orrery.colors
    val turn by animateFloatAsState(if (expanded) 90f else 0f, Orrery.motion.fast(), label = "chevron")
    val markColor = when (mark) {
        "A", "?" -> colors.done
        "D", "!" -> colors.error
        else -> colors.waiting
    }
    Row(
        modifier
            .fillMaxWidth()
            .alpha(if (entry.outOfRoot) 0.6f else 1f)
            .then(if (entry.outOfRoot) Modifier else Modifier.clickable(onClick = onClick))
            .defaultMinSize(minHeight = 44.dp)
            .padding(start = 12.dp + 18.dp * depth, end = 12.dp)
            .testTag("explorer-row-${entry.name}"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.width(22.dp)) {
            if (entry.directory) {
                Icon(Icons.Rounded.ChevronRight, contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(20.dp).rotate(turn))
            }
        }
        if (entry.directory) {
            Icon(if (expanded) Icons.Rounded.FolderOpen else Icons.Rounded.Folder, contentDescription = null, tint = colors.accent, modifier = Modifier.size(22.dp))
        } else {
            Icon(glyphIcon(fileGlyph(entry.name)), contentDescription = null, tint = colors.inkMuted, modifier = Modifier.size(22.dp))
        }
        Spacer(Modifier.width(10.dp))
        Text(
            text = entry.name,
            style = Orrery.type.body.copy(fontSize = 15.sp, fontStyle = if (entry.outOfRoot) FontStyle.Italic else FontStyle.Normal, color = if (entry.outOfRoot) colors.inkMuted else colors.ink),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        when {
            loading -> PulseDot(color = colors.inkMuted)
            mark != null -> Text(
                text = mark,
                style = Orrery.type.caption.copy(fontSize = 13.sp, fontWeight = FontWeight.ExtraBold, color = markColor),
                modifier = Modifier.semantics { contentDescription = mark }.testTag("explorer-mark-${entry.name}"),
            )
            dirty -> Box(Modifier.size(7.dp).background(colors.waiting, CircleShape))
        }
    }
}

package dev.ccm.orrery.remote.feature.viewers.ui.git

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.baseName
import dev.ccm.orrery.remote.feature.viewers.domain.git.CommitDetail
import dev.ccm.orrery.remote.feature.viewers.domain.git.CommitFile
import dev.ccm.orrery.remote.feature.viewers.ui.AsyncPanel

@Composable
fun CommitScreen(vm: CommitViewModel, onBack: () -> Unit, onOpenFile: (CommitFile) -> Unit, modifier: Modifier = Modifier) {
    val state by vm.state.collectAsStateWithLifecycle()
    Column(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        OrreryTopBar(title = stringResource(R.string.v_commit_detail), onBack = onBack, backDescription = stringResource(R.string.back))
        AsyncPanel(state, onRetry = vm::reload) { detail -> CommitBody(detail, onOpenFile) }
    }
}

@Composable
fun CommitBody(detail: CommitDetail, onOpenFile: (CommitFile) -> Unit) {
    LazyColumn(
        Modifier.fillMaxSize().testTag("commit-body"),
        contentPadding = navBarContentPadding(start = 16.dp, end = 16.dp, bottom = 16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(key = "head") {
            Column(Modifier.padding(top = 8.dp, bottom = 4.dp)) {
                SelectionContainer {
                    Text(detail.message, style = Orrery.type.title, modifier = Modifier.testTag("commit-message-text"))
                }
                Text(
                    "${detail.shortHash}, ${detail.author}, ${ageText(detail.time)}",
                    style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted),
                    modifier = Modifier.padding(top = 8.dp),
                )
                Text(
                    pluralStringResource(R.plurals.v_files_changed, detail.files.size, detail.files.size),
                    style = Orrery.type.caption.copy(color = Orrery.colors.inkMuted, fontWeight = FontWeight.Bold),
                    modifier = Modifier.padding(top = 16.dp),
                )
            }
        }
        items(detail.files, key = { it.path }) { file -> CommitFileRow(file, onOpenFile) }
    }
}

@Composable
private fun CommitFileRow(file: CommitFile, onOpen: (CommitFile) -> Unit) {
    val slash = file.path.lastIndexOf('/')
    val tone = when (file.kind) {
        "added" -> Orrery.colors.done
        "deleted" -> Orrery.colors.error
        else -> Orrery.colors.waiting
    }
    val mark = when (file.kind) {
        "added" -> "A"
        "deleted" -> "D"
        "renamed" -> "R"
        else -> "M"
    }
    ListRow(
        title = baseName(file.path),
        subtitle = if (slash > 0) file.path.substring(0, slash) else null,
        leading = {
            Box(Modifier.size(22.dp).clip(RoundedCornerShape(6.dp)).background(tone.copy(alpha = 0.16f)), contentAlignment = Alignment.Center) {
                Text(mark, style = Orrery.type.caption.copy(color = tone, fontWeight = FontWeight.ExtraBold))
            }
        },
        trailing = {
            val added = file.added
            val removed = file.removed
            if (added != null || removed != null) {
                Row {
                    Text("+${added ?: 0}", style = Orrery.type.caption.copy(color = Orrery.colors.diffAdd))
                    Text("-${removed ?: 0}", style = Orrery.type.caption.copy(color = Orrery.colors.diffDel), modifier = Modifier.padding(start = 6.dp))
                }
            }
        },
        enabled = !file.binary,
        onClick = if (file.binary) null else ({ onOpen(file) }),
        modifier = Modifier.fillMaxWidth().testTag("commit-file-${file.path}"),
    )
}

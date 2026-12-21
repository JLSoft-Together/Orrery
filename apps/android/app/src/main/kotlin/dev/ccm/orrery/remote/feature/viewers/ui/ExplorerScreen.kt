package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.outlined.SearchOff
import androidx.compose.material.icons.rounded.FolderOpen
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.asString
import dev.ccm.orrery.remote.core.kit.EmptyState
import dev.ccm.orrery.remote.core.kit.ErrorState
import dev.ccm.orrery.remote.core.kit.ListRow
import dev.ccm.orrery.remote.core.kit.OrreryIconButton
import dev.ccm.orrery.remote.core.kit.OrreryTextField
import dev.ccm.orrery.remote.core.kit.OrreryTopBar
import dev.ccm.orrery.remote.core.kit.SkeletonLines
import dev.ccm.orrery.remote.core.kit.navBarContentPadding
import dev.ccm.orrery.remote.core.theme.Orrery
import dev.ccm.orrery.remote.feature.viewers.domain.AsyncState
import dev.ccm.orrery.remote.feature.viewers.domain.FileList
import dev.ccm.orrery.remote.feature.viewers.domain.baseName
import dev.ccm.orrery.remote.feature.viewers.domain.fileGlyph
import dev.ccm.orrery.remote.feature.viewers.domain.fileTarget
import dev.ccm.orrery.remote.feature.viewers.domain.joinPath

@Composable
fun ExplorerScreen(vm: ExplorerViewModel, onBack: () -> Unit, onOpenFile: (String) -> Unit, modifier: Modifier = Modifier) {
    val ui by vm.ui.collectAsStateWithLifecycle()
    val files by vm.files.state.collectAsStateWithLifecycle()
    BackHandler(enabled = ui.searching) { vm.stopSearch() }
    Column(modifier.fillMaxSize().background(Orrery.colors.canvas)) {
        if (ui.searching) {
            SearchBar(ui.query, vm::setQuery, vm::stopSearch)
        } else {
            OrreryTopBar(
                title = baseName(vm.root),
                onBack = onBack,
                backDescription = stringResource(R.string.back),
                actions = {
                    OrreryIconButton(Icons.Rounded.Search, stringResource(R.string.v_find_file), vm::startSearch, modifier = Modifier.testTag("explorer-search-button"))
                },
            )
        }
        Box(Modifier.weight(1f).fillMaxWidth()) {
            if (ui.searching) {
                SearchBody(ui, files, vm, onOpenFile)
            } else {
                TreeBody(ui, vm, onOpenFile)
            }
        }
    }
}

@Composable
private fun SearchBar(query: String, onQuery: (String) -> Unit, onClose: () -> Unit) {
    Row(Modifier.fillMaxWidth().statusBarsPadding().padding(start = 4.dp, end = 12.dp, top = 6.dp, bottom = 6.dp), verticalAlignment = Alignment.CenterVertically) {
        OrreryIconButton(Icons.AutoMirrored.Rounded.ArrowBack, stringResource(R.string.back), onClose)
        OrreryTextField(
            value = query,
            onValueChange = onQuery,
            placeholder = stringResource(R.string.v_find_file),
            modifier = Modifier.weight(1f).testTag("explorer-search"),
        )
    }
}

@Composable
private fun SearchBody(ui: ExplorerUi, files: AsyncState<FileList>, vm: ExplorerViewModel, onOpenFile: (String) -> Unit) {
    AsyncPanel(state = files, onRetry = vm.files::reload) { list ->
        val query = ui.query.trim()
        when {
            query.isEmpty() -> EmptyState(title = stringResource(R.string.v_find_file_hint), art = { Icon(Icons.Rounded.Search, null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) })
            ui.hits.isEmpty() -> EmptyState(title = stringResource(R.string.v_no_matches), art = { Icon(Icons.Outlined.SearchOff, null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) })
            else -> LazyColumn(
                Modifier.fillMaxSize().testTag("explorer-hits"),
                contentPadding = navBarContentPadding(16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(ui.hits, key = { it }) { rel ->
                    val target = fileTarget(rel)
                    ListRow(
                        title = target.name,
                        subtitle = target.parent,
                        leading = { Icon(glyphIcon(fileGlyph(target.name)), null, tint = Orrery.colors.inkMuted) },
                        onClick = { onOpenFile(joinPath(vm.root, rel)) },
                        modifier = Modifier.testTag("explorer-hit-$rel"),
                    )
                }
                if (list.truncated || ui.truncated) {
                    item { Text(stringResource(R.string.v_list_truncated), style = Orrery.type.caption, modifier = Modifier.padding(16.dp)) }
                }
            }
        }
    }
}

@Composable
private fun TreeBody(ui: ExplorerUi, vm: ExplorerViewModel, onOpenFile: (String) -> Unit) {
    val error = ui.rootError
    when {
        error != null && !ui.rootLoaded -> ErrorState(onRetry = vm::retryRoot, body = viewerErrorText(error).asString(), retryLabel = stringResource(R.string.v_retry))
        !ui.rootLoaded -> SkeletonLines(Modifier.fillMaxSize().testTag("explorer-skeleton"), count = 12, lineHeight = 16.dp, gap = 16.dp)
        ui.rows.isEmpty() -> EmptyState(
            title = stringResource(R.string.v_folder_empty),
            art = { Icon(Icons.Rounded.FolderOpen, null, tint = Orrery.colors.inkFaint, modifier = Modifier.padding(8.dp)) },
        )
        else -> PullToRefreshBox(isRefreshing = ui.refreshing, onRefresh = vm::pullRefresh, modifier = Modifier.fillMaxSize()) {
            LazyColumn(Modifier.fillMaxSize().testTag("explorer-list"), contentPadding = navBarContentPadding()) {
                items(ui.rows, key = { "${it.depth}:${it.entry.path}" }) { row ->
                    val entry = row.entry
                    ExplorerRow(
                        entry = entry,
                        depth = row.depth,
                        expanded = entry.path in ui.expanded,
                        loading = entry.path in ui.busy,
                        mark = ui.marks.markOf(entry.path),
                        dirty = entry.directory && ui.marks.dirty(entry.path),
                        onClick = { if (entry.directory) vm.toggle(entry) else onOpenFile(entry.path) },
                    )
                }
            }
        }
    }
}

package dev.ccm.orrery.remote.feature.viewers.ui

import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.text.input.setTextAndPlaceCursorAtEnd
import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import dev.ccm.orrery.remote.R
import dev.ccm.orrery.remote.core.i18n.UiText
import dev.ccm.orrery.remote.feature.viewers.data.ViewerSource
import dev.ccm.orrery.remote.feature.viewers.domain.CodeText
import dev.ccm.orrery.remote.feature.viewers.domain.FileKind
import dev.ccm.orrery.remote.feature.viewers.domain.FileView
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerFailure
import dev.ccm.orrery.remote.feature.viewers.domain.ViewerReply
import dev.ccm.orrery.remote.feature.viewers.domain.mtimeJson
import dev.ccm.orrery.remote.feature.viewers.domain.samePath
import dev.ccm.orrery.remote.feature.viewers.domain.str
import dev.ccm.orrery.remote.remote.command.RoleNeed
import dev.ccm.orrery.remote.remote.command.ToastMessage
import dev.ccm.orrery.remote.remote.command.roleAllows
import dev.ccm.orrery.remote.remote.command.roleNeedMessage
import dev.ccm.orrery.remote.remote.role.DeviceRole
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.launchIn
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.onEach
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

data class FileUi(
    val file: FileView? = null,
    val code: CodeText = CodeText.Empty,
    val error: Throwable? = null,
    val loading: Boolean = true,
    val editing: Boolean = false,
    val saving: Boolean = false,
    val diskChanged: Boolean = false,
    val role: DeviceRole = DeviceRole.Full,
) {
    val full: Boolean
        get() = role.canFull
}

const val FILE_DEBOUNCE_MILLIS = 350L
const val OWN_SAVE_WINDOW_MILLIS = 3_000L

class FileViewModel(
    val machineId: String,
    val root: String,
    val path: String,
    val line: Int?,
    source: ViewerSource,
    private val work: CoroutineDispatcher = Dispatchers.Default,
    private val now: () -> Long = System::currentTimeMillis,
) : ViewModel() {
    private val api = source.api(machineId)
    private val state = MutableStateFlow(FileUi())
    private val toastFlow = MutableSharedFlow<ToastMessage>(extraBufferCapacity = 8)
    private var debounce: Job? = null
    private var lastSave = Long.MIN_VALUE / 2
    private var base = 0.0

    val editor = TextFieldState()

    val editText: String
        get() = editor.text.toString()

    val ui: StateFlow<FileUi> = state.asStateFlow()

    val toasts: SharedFlow<ToastMessage> = toastFlow.asSharedFlow()

    val dirty: Boolean
        get() = state.value.editing && editText != (state.value.file?.text ?: "")

    init {
        api.watch("fs", root)
        api.events.onEach(::onEvent).launchIn(viewModelScope)
        source.view(machineId).map { it.role }.onEach { role -> state.update { it.copy(role = role) } }.launchIn(viewModelScope)
        load()
    }

    private fun onEvent(event: JsonObject) {
        if (event["t"].str() != "fs.changed") return
        val paths = event["paths"] as? JsonArray ?: return
        if (paths.none { p -> (p as? JsonPrimitive)?.takeIf { it.isString }?.content?.let { samePath(it, path) } == true }) return
        val own = state.value.saving || now() - lastSave < OWN_SAVE_WINDOW_MILLIS
        if (state.value.editing) {
            if (!own) state.update { it.copy(diskChanged = true) }
            return
        }
        debounce?.cancel()
        debounce = viewModelScope.launch {
            delay(FILE_DEBOUNCE_MILLIS)
            loadNow()
        }
    }

    fun load() {
        viewModelScope.launch { loadNow() }
    }

    private suspend fun loadNow() {
        state.update { it.copy(loading = true) }
        try {
            val reply = api.call("fs.read", strFields(path))
            val file = FileView.parse((reply as? ViewerReply.Done)?.map ?: JsonObject(emptyMap()))
            val code = highlight(file)
            base = file.mtimeMs
            state.update { it.copy(file = file, code = code, error = null, loading = false, diskChanged = false, editing = false) }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            state.update { it.copy(error = error, loading = false) }
        }
    }

    private suspend fun highlight(file: FileView): CodeText {
        val text = file.text
        if (file.kind != FileKind.Text || text == null) return CodeText.Empty
        return withContext(work) { CodeText.of(text, file.lang) }
    }

    fun startEdit() {
        val current = state.value
        if (!current.full) {
            toastFlow.tryEmit(ToastMessage(roleNeedMessage(RoleNeed.Full)))
            return
        }
        val file = current.file ?: return
        if (!file.editable) return
        editor.setTextAndPlaceCursorAtEnd(file.text.orEmpty())
        state.update { it.copy(editing = true, diskChanged = false) }
    }

    fun edit(text: String) {
        editor.setTextAndPlaceCursorAtEnd(text)
    }

    fun discard() {
        state.update { it.copy(editing = false) }
    }

    fun save() {
        val current = state.value
        val file = current.file ?: return
        if (!roleAllows(current.role, RoleNeed.Full)) {
            toastFlow.tryEmit(ToastMessage(roleNeedMessage(RoleNeed.Full)))
            return
        }
        if (current.saving) return
        state.update { it.copy(saving = true) }
        viewModelScope.launch { writeNow(file, editText) }
    }

    private suspend fun writeNow(file: FileView, text: String) {
        try {
            val fields = JsonObject(
                mapOf("path" to JsonPrimitive(path), "text" to JsonPrimitive(text), "base" to mtimeJson(base)),
            )
            when (val reply = api.call("fs.write", fields)) {
                ViewerReply.Pending -> {
                    lastSave = now()
                    toast(UiText.Res(R.string.v_wait_confirm))
                    state.update { it.copy(saving = false) }
                }
                ViewerReply.Cancelled -> {
                    toast(UiText.Res(R.string.v_cancelled))
                    state.update { it.copy(saving = false) }
                }
                is ViewerReply.Done -> {
                    lastSave = now()
                    val mtime = (reply.map["mtimeMs"] as? JsonPrimitive)?.takeIf { !it.isString }?.content?.toDoubleOrNull()
                    if (mtime != null) base = mtime
                    val saved = FileView(FileKind.Text, file.path, text.toByteArray(Charsets.UTF_8).size.toLong(), base, text, file.lang, file.eol, file.bom)
                    val code = highlight(saved)
                    state.update { it.copy(saving = false, editing = false, file = saved, code = code) }
                    toast(UiText.Res(R.string.v_saved))
                }
            }
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            val conflict = (error as? ViewerFailure)?.code == "conflict"
            state.update { it.copy(saving = false, diskChanged = it.diskChanged || conflict) }
            toast(viewerErrorText(error))
        }
    }

    fun toast(text: UiText) {
        toastFlow.tryEmit(ToastMessage(text))
    }

    public override fun onCleared() {
        api.unwatch("fs", root)
    }

    private fun strFields(value: String) = JsonObject(mapOf("path" to JsonPrimitive(value)))
}

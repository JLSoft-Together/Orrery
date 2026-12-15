package dev.ccm.orrery.remote.feature.viewers.domain.git

import dev.ccm.orrery.remote.feature.viewers.domain.flag
import dev.ccm.orrery.remote.feature.viewers.domain.intOr0
import dev.ccm.orrery.remote.feature.viewers.domain.num
import dev.ccm.orrery.remote.feature.viewers.domain.objects
import dev.ccm.orrery.remote.feature.viewers.domain.str
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive

data class LogCommit(
    val hash: String,
    val parents: List<String>,
    val author: String,
    val time: Long,
    val refs: String,
    val subject: String,
) {
    val shortHash: String
        get() = hash.take(SHORT_HASH)

    val merge: Boolean
        get() = parents.size > 1

    val decorations: List<String>
        get() = refs.split(',').map { it.trim() }.filter { it.isNotEmpty() }

    companion object {
        fun parse(m: JsonObject): LogCommit? {
            val hash = m["hash"].str() ?: return null
            return LogCommit(
                hash = hash,
                parents = (m["parents"] as? JsonArray)?.mapNotNull { (it as? JsonPrimitive)?.takeIf { p -> p.isString }?.content }.orEmpty(),
                author = m["author"].str().orEmpty(),
                time = m["time"].num()?.toLong() ?: 0L,
                refs = m["refs"].str().orEmpty(),
                subject = m["subject"].str().orEmpty(),
            )
        }
    }
}

data class LogPageData(val commits: List<LogCommit>, val more: Boolean) {
    companion object {
        fun parse(m: JsonObject): LogPageData = LogPageData(
            commits = m["commits"].objects().mapNotNull { LogCommit.parse(it) },
            more = m["more"].flag(),
        )
    }
}

data class LocalRef(
    val ref: String,
    val name: String,
    val upstream: String? = null,
    val ahead: Int = 0,
    val behind: Int = 0,
    val gone: Boolean = false,
)

data class NamedRef(val ref: String, val name: String)

data class RefsInfo(
    val head: String?,
    val local: List<LocalRef>,
    val remotes: List<NamedRef>,
    val tags: List<NamedRef>,
) {
    companion object {
        fun parse(m: JsonObject): RefsInfo = RefsInfo(
            head = (m["head"] as? JsonObject)?.get("branch").str(),
            local = m["local"].objects().mapNotNull { r ->
                val ref = r["ref"].str() ?: return@mapNotNull null
                LocalRef(ref, r["name"].str() ?: ref, r["upstream"].str(), r["ahead"].intOr0(), r["behind"].intOr0(), r["gone"].flag())
            },
            remotes = m["remotes"].objects().flatMap { g -> g["refs"].objects().mapNotNull(::namedRef) },
            tags = m["tags"].objects().mapNotNull(::namedRef),
        )

        private fun namedRef(r: JsonObject): NamedRef? {
            val ref = r["ref"].str() ?: return null
            return NamedRef(ref, r["name"].str() ?: ref)
        }
    }
}

data class CommitFile(val path: String, val kind: String, val added: Int?, val removed: Int?, val binary: Boolean)

data class CommitDetail(
    val hash: String,
    val author: String,
    val message: String,
    val time: Long,
    val files: List<CommitFile>,
) {
    val shortHash: String
        get() = hash.take(SHORT_HASH)

    companion object {
        fun parse(m: JsonObject): CommitDetail = CommitDetail(
            hash = m["hash"].str().orEmpty(),
            author = m["author"].str().orEmpty(),
            message = m["message"].str().orEmpty(),
            time = m["authorTime"].num()?.toLong() ?: 0L,
            files = m["files"].objects().mapNotNull { f ->
                val path = f["path"].str() ?: return@mapNotNull null
                CommitFile(path, f["kind"].str() ?: "modified", f["added"].num()?.toInt(), f["removed"].num()?.toInt(), f["binary"].flag())
            },
        )
    }
}

data class PushPreview(
    val local: String,
    val remote: String,
    val branch: String,
    val exists: Boolean,
    val hasUpstream: Boolean,
    val commits: List<LogCommit>,
    val more: Boolean,
) {
    val target: String
        get() = "$remote/$branch"

    companion object {
        fun parse(m: JsonObject): PushPreview = PushPreview(
            local = m["local"].str().orEmpty(),
            remote = m["remote"].str() ?: "origin",
            branch = m["branch"].str().orEmpty(),
            exists = m["exists"].flag(),
            hasUpstream = m["hasUpstream"].flag(),
            commits = m["commits"].objects().mapNotNull { LogCommit.parse(it) },
            more = m["more"].flag(),
        )
    }
}

const val SHORT_HASH = 7

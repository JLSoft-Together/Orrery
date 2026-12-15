package dev.ccm.orrery.remote.feature.viewers.domain

private fun words(text: String): Set<String> = text.split(' ').filter { it.isNotEmpty() }.toSet()

private val javaLike = "abstract assert break case catch class const continue default do else enum extends final finally for goto if implements import instanceof interface native new package private protected public return static strictfp super switch synchronized this throw throws transient try var void volatile while record sealed permits yield"

private val kotlin = LangSpec(
    keywords = words("abstract actual annotation as break by catch class companion const constructor continue crossinline data delegate do dynamic else enum expect external final finally for fun get if import in infix init inline inner interface internal is lateinit noinline object open operator out override package private protected public reified return sealed set super suspend tailrec this throw try typealias typeof val value var vararg when where while"),
    types = words("Int Long String Boolean Unit Any Nothing Float Double Char Byte Short List Map Set Array"),
    charQuote = true,
    triple = true,
    annotation = true,
)

private val java = LangSpec(
    keywords = words(javaLike),
    types = words("int long double float boolean char byte short String Object"),
    charQuote = true,
    triple = true,
    annotation = true,
)

private val dart = LangSpec(
    keywords = words("abstract as assert async await break case catch class const continue covariant default deferred do dynamic else enum export extends extension external factory final finally for get hide if implements import in interface is late library mixin new on operator part required rethrow return sealed set show static super switch sync this throw try typedef var void while with yield"),
    types = words("int double num bool String List Map Set Object Future Stream"),
    triple = true,
    annotation = true,
)

private val swift = LangSpec(
    keywords = words("associatedtype class deinit enum extension fileprivate func import init inout internal let open operator private protocol public rethrows static struct subscript typealias var break case continue default defer do else fallthrough for guard if in repeat return switch where while as catch is super self throw throws try async await actor some any"),
    types = words("Int String Bool Double Float Array Dictionary Set Void Any"),
    literals = setOf("true", "false", "nil"),
    quotes = "\"",
    triple = true,
    annotation = true,
)

private val script = LangSpec(
    keywords = words("break case catch class const continue debugger default delete do else export extends finally for function if import in instanceof let new return super switch this throw try typeof var void while with yield async await of static get set from as interface type enum implements namespace declare readonly abstract public private protected keyof"),
    types = words("string number boolean any unknown never object Promise Array Map Set Record"),
    literals = setOf("true", "false", "null", "undefined", "NaN"),
    backtick = true,
)

private val rust = LangSpec(
    keywords = words("as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while"),
    types = words("i8 i16 i32 i64 i128 isize u8 u16 u32 u64 u128 usize f32 f64 bool char str String Vec Option Result Box"),
    literals = setOf("true", "false"),
    charQuote = true,
    hashAttr = true,
)

private val go = LangSpec(
    keywords = words("break case chan const continue default defer else fallthrough for func go goto if import interface map package range return select struct switch type var"),
    types = words("int int8 int16 int32 int64 uint uint8 uint16 uint32 uint64 float32 float64 string bool error byte rune any"),
    literals = setOf("true", "false", "nil", "iota"),
    charQuote = true,
    backtick = true,
)

private val c = LangSpec(
    keywords = words("auto break case char const continue default do double else enum extern float for goto if inline int long register return short signed sizeof static struct switch typedef union unsigned void volatile while class namespace new delete template typename using public private protected virtual override this try catch throw constexpr explicit operator"),
    types = words("bool size_t uint8_t uint16_t uint32_t uint64_t int8_t int16_t int32_t int64_t string vector"),
    literals = setOf("true", "false", "nullptr", "NULL"),
    charQuote = true,
    preproc = true,
)

private val csharp = LangSpec(
    keywords = words("using namespace class struct interface enum public private protected internal static readonly const void var new return if else for foreach while do switch case break continue try catch finally throw async await this base override virtual abstract sealed partial get set in out ref params is as"),
    types = words("int long double float bool char byte short string object decimal"),
    charQuote = true,
)

private val groovy = LangSpec(
    keywords = words("$javaLike def trait as in"),
    types = words("int long double float boolean char byte short String Object"),
    triple = true,
    annotation = true,
)

private val python = LangSpec(
    keywords = words("and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield match case"),
    types = words("int str float bool list dict set tuple self cls"),
    literals = setOf("True", "False", "None"),
    lineComments = listOf("#"),
    block = null,
    triple = true,
    annotation = true,
)

private val ruby = LangSpec(
    keywords = words("alias and begin break case class def do else elsif end ensure for if in module next not or redo rescue retry return self super then undef unless until when while yield"),
    literals = setOf("true", "false", "nil"),
    lineComments = listOf("#"),
    block = null,
    symbols = true,
)

private val bash = LangSpec(
    keywords = words("if then else elif fi for while until do done case esac function in select return exit local export readonly declare unset shift break continue source alias FROM RUN CMD COPY ADD ENV ARG WORKDIR EXPOSE ENTRYPOINT"),
    literals = setOf("true", "false"),
    lineComments = listOf("#"),
    block = null,
    dollarVars = true,
    capitalTypes = false,
)

private val sql = LangSpec(
    keywords = words("select from where insert into values update set delete create table alter drop index join inner left right outer on group by order having limit offset as and or not is in like between distinct union all case when then else end primary key foreign references default unique with exists"),
    types = words("int integer varchar text bool boolean date timestamp bigint numeric float double"),
    lineComments = listOf("--"),
    ignoreCase = true,
    capitalTypes = false,
)

private val json = LangSpec(
    keywords = emptySet(),
    lineComments = emptyList(),
    block = null,
    quotes = "\"",
    attrColon = true,
    capitalTypes = false,
)

private val yaml = LangSpec(
    keywords = emptySet(),
    literals = setOf("true", "false", "null", "yes", "no", "on", "off", "~"),
    lineComments = listOf("#"),
    block = null,
    attrColon = true,
    colonSpace = true,
    identDash = true,
    capitalTypes = false,
)

private val ini = LangSpec(
    keywords = emptySet(),
    lineComments = listOf("#", ";"),
    block = null,
    attrEq = true,
    capitalTypes = false,
)

private val css = LangSpec(
    keywords = emptySet(),
    types = emptySet(),
    lineComments = emptyList(),
    annotation = true,
    attrColon = true,
    identDash = true,
    hashColor = true,
    capitalTypes = false,
)

private val alias = mapOf(
    "kt" to "kotlin", "kts" to "kotlin", "java" to "java", "dart" to "dart", "swift" to "swift",
    "ts" to "ts", "tsx" to "ts", "typescript" to "ts", "js" to "ts", "jsx" to "ts", "mjs" to "ts", "cjs" to "ts", "javascript" to "ts", "vue" to "xml",
    "rs" to "rust", "rust" to "rust", "go" to "go", "golang" to "go",
    "c" to "c", "h" to "c", "hpp" to "c", "cc" to "c", "cpp" to "c", "cxx" to "c", "objectivec" to "c", "m" to "c",
    "cs" to "cs", "csharp" to "cs", "gradle" to "groovy", "groovy" to "groovy",
    "py" to "python", "python" to "python", "rb" to "ruby", "ruby" to "ruby",
    "sh" to "bash", "zsh" to "bash", "bash" to "bash", "shell" to "bash", "dockerfile" to "bash", "makefile" to "bash",
    "sql" to "sql", "json" to "json", "jsonc" to "json", "yml" to "yaml", "yaml" to "yaml",
    "toml" to "ini", "ini" to "ini", "properties" to "ini", "css" to "css", "scss" to "css", "less" to "css",
    "xml" to "xml", "html" to "xml", "svg" to "xml", "plist" to "xml", "md" to "md", "markdown" to "md",
    "kotlin" to "kotlin",
)

private val specs = mapOf(
    "kotlin" to kotlin, "java" to java, "dart" to dart, "swift" to swift, "ts" to script, "rust" to rust, "go" to go, "c" to c,
    "cs" to csharp, "groovy" to groovy, "python" to python, "ruby" to ruby, "bash" to bash, "sql" to sql,
    "json" to json, "yaml" to yaml, "ini" to ini, "css" to css,
)

internal fun grammarOf(lang: String?): Grammar? {
    if (lang == null) return null
    val id = alias[lang.lowercase()] ?: return null
    return when (id) {
        "xml" -> Grammar.Xml
        "md" -> Grammar.Markdown
        else -> specs[id]?.let { Grammar.Code(it) }
    }
}

fun languageOf(lang: String?): String? = if (grammarOf(lang) == null) null else alias[lang!!.lowercase()]

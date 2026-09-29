use std::collections::HashMap;
use std::sync::Arc;

use super::css::CssSyntaxHighlighter;
use super::generic::GenericSyntaxHighlighter;
use super::language_spec::LanguageSpec;
use super::markdown::MarkdownSyntaxHighlighter;
use super::markup::MarkupSyntaxHighlighter;
use super::yaml::YamlSyntaxHighlighter;
use super::{Language, SyntaxHighlighter};

const C_LINE: [&str; 1] = ["//"];
const C_BLOCK_START: &str = "/*";
const C_BLOCK_END: &str = "*/";

fn generic(keywords: Vec<&'static str>, line_comments: Vec<&'static str>) -> Arc<dyn SyntaxHighlighter> {
    Arc::new(GenericSyntaxHighlighter::new(&LanguageSpec::new(keywords, line_comments)))
}

fn generic_block(
    keywords: Vec<&'static str>,
    line_comments: Vec<&'static str>,
    block_start: &'static str,
    block_end: &'static str,
) -> Arc<dyn SyntaxHighlighter> {
    Arc::new(GenericSyntaxHighlighter::new(&LanguageSpec::with_block(
        keywords,
        line_comments,
        block_start,
        block_end,
    )))
}

fn generic_ci(keywords: Vec<&'static str>, line_comments: Vec<&'static str>) -> Arc<dyn SyntaxHighlighter> {
    Arc::new(GenericSyntaxHighlighter::new(
        &LanguageSpec::new(keywords, line_comments).case_insensitive(),
    ))
}

fn generic_ci_block(
    keywords: Vec<&'static str>,
    line_comments: Vec<&'static str>,
    block_start: &'static str,
    block_end: &'static str,
) -> Arc<dyn SyntaxHighlighter> {
    Arc::new(GenericSyntaxHighlighter::new(
        &LanguageSpec::with_block(keywords, line_comments, block_start, block_end).case_insensitive(),
    ))
}

/// Строит карту "расширение файла -> подсветка + отображаемое имя языка",
/// портировано из `SyntaxHighlighters.buildMap()`.
pub fn build_map() -> HashMap<&'static str, Language> {
    let c_line: Vec<&'static str> = C_LINE.to_vec();

    let java = generic_block(
        vec![
            "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const",
            "continue", "default", "do", "double", "else", "enum", "extends", "final", "finally", "float",
            "for", "goto", "if", "implements", "import", "instanceof", "int", "interface", "long", "native",
            "new", "package", "private", "protected", "public", "record", "return", "sealed", "short",
            "static", "strictfp", "super", "switch", "synchronized", "this", "throw", "throws", "transient",
            "try", "void", "volatile", "while", "yield", "true", "false", "null", "var",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let c_cpp = generic_block(
        vec![
            "auto", "break", "case", "char", "const", "continue", "default", "do", "double", "else", "enum",
            "extern", "float", "for", "goto", "if", "inline", "int", "long", "register", "restrict", "return",
            "short", "signed", "sizeof", "static", "struct", "switch", "typedef", "union", "unsigned", "void",
            "volatile", "while", "class", "namespace", "public", "private", "protected", "friend", "virtual",
            "template", "typename", "using", "new", "delete", "try", "catch", "throw", "this", "true", "false",
            "nullptr", "constexpr", "explicit", "operator", "override", "final",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let csharp = generic_block(
        vec![
            "abstract", "as", "base", "bool", "break", "byte", "case", "catch", "char", "checked", "class",
            "const", "continue", "decimal", "default", "delegate", "do", "double", "else", "enum", "event",
            "explicit", "extern", "false", "finally", "fixed", "float", "for", "foreach", "goto", "if",
            "implicit", "in", "int", "interface", "internal", "is", "lock", "long", "namespace", "new", "null",
            "object", "operator", "out", "override", "params", "private", "protected", "public", "readonly",
            "record", "ref", "return", "sbyte", "sealed", "short", "sizeof", "stackalloc", "static", "string",
            "struct", "switch", "this", "throw", "true", "try", "typeof", "uint", "ulong", "unchecked",
            "unsafe", "ushort", "using", "var", "virtual", "void", "volatile", "while", "async", "await",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let js_keywords: Vec<&'static str> = vec![
        "async", "await", "break", "case", "catch", "class", "const", "continue", "debugger", "default",
        "delete", "do", "else", "export", "extends", "finally", "for", "function", "if", "import", "in",
        "instanceof", "let", "new", "null", "of", "return", "static", "super", "switch", "this", "throw",
        "true", "false", "try", "typeof", "undefined", "var", "void", "while", "with", "yield",
    ];
    let javascript = generic_block(js_keywords.clone(), c_line.clone(), C_BLOCK_START, C_BLOCK_END);

    let mut ts_keywords = js_keywords.clone();
    ts_keywords.extend([
        "interface", "type", "enum", "implements", "private", "protected", "public", "readonly", "namespace",
        "declare", "abstract", "as", "is",
    ]);
    let typescript = generic_block(ts_keywords, c_line.clone(), C_BLOCK_START, C_BLOCK_END);

    let python = generic(
        vec![
            "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue",
            "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
            "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
        ],
        vec!["#"],
    );

    let go = generic_block(
        vec![
            "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough", "for",
            "func", "go", "goto", "if", "import", "interface", "map", "package", "range", "return", "select",
            "struct", "switch", "type", "var", "true", "false", "nil",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let rust = generic_block(
        vec![
            "as", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for",
            "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self",
            "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where", "while",
            "async", "await",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let kotlin = generic_block(
        vec![
            "as", "break", "class", "continue", "do", "else", "false", "for", "fun", "if", "in", "interface",
            "is", "null", "object", "package", "return", "super", "this", "throw", "true", "try", "typealias",
            "val", "var", "when", "while", "by", "companion", "constructor", "data", "enum", "import", "init",
            "internal", "override", "private", "protected", "public", "sealed", "suspend",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let swift = generic_block(
        vec![
            "associatedtype", "class", "deinit", "enum", "extension", "func", "import", "init", "inout",
            "internal", "let", "open", "operator", "private", "protocol", "public", "rethrows", "static",
            "struct", "subscript", "typealias", "var", "break", "case", "continue", "default", "defer", "do",
            "else", "fallthrough", "for", "guard", "if", "in", "repeat", "return", "switch", "where", "while",
            "as", "Any", "catch", "false", "is", "nil", "self", "Self", "super", "throw", "throws", "true", "try",
        ],
        c_line.clone(),
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let php = generic_block(
        vec![
            "abstract", "and", "array", "as", "break", "callable", "case", "catch", "class", "clone", "const",
            "continue", "declare", "default", "do", "echo", "else", "elseif", "empty", "extends", "final",
            "finally", "fn", "for", "foreach", "function", "global", "goto", "if", "implements", "include",
            "include_once", "instanceof", "insteadof", "interface", "isset", "list", "match", "namespace",
            "new", "or", "print", "private", "protected", "public", "require", "require_once", "return",
            "static", "switch", "throw", "trait", "try", "unset", "use", "var", "while", "xor", "yield", "true",
            "false", "null",
        ],
        vec!["//", "#"],
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let ruby = generic(
        vec![
            "BEGIN", "END", "alias", "and", "begin", "break", "case", "class", "def", "defined?", "do", "else",
            "elsif", "end", "ensure", "false", "for", "if", "in", "module", "next", "nil", "not", "or", "redo",
            "rescue", "retry", "return", "self", "super", "then", "true", "undef", "unless", "until", "when",
            "while", "yield",
        ],
        vec!["#"],
    );

    let sql = generic_ci_block(
        vec![
            "SELECT", "FROM", "WHERE", "INSERT", "INTO", "VALUES", "UPDATE", "SET", "DELETE", "CREATE", "TABLE",
            "ALTER", "DROP", "JOIN", "INNER", "LEFT", "RIGHT", "OUTER", "ON", "AS", "AND", "OR", "NOT", "NULL",
            "IS", "IN", "LIKE", "GROUP", "BY", "ORDER", "HAVING", "LIMIT", "DISTINCT", "UNION", "ALL", "EXISTS",
            "BETWEEN", "CASE", "WHEN", "THEN", "ELSE", "END", "PRIMARY", "KEY", "FOREIGN", "REFERENCES",
            "DEFAULT", "INDEX", "VIEW", "TRIGGER", "PROCEDURE", "FUNCTION", "DECLARE", "BEGIN", "COMMIT",
            "ROLLBACK", "TRANSACTION",
        ],
        vec!["--"],
        C_BLOCK_START,
        C_BLOCK_END,
    );

    let json = generic(vec!["true", "false", "null"], vec![]);

    let shell = generic(
        vec![
            "if", "then", "else", "elif", "fi", "for", "while", "until", "do", "done", "case", "esac",
            "function", "in", "return", "break", "continue", "local", "export", "readonly", "shift", "exit",
            "echo", "true", "false",
        ],
        vec!["#"],
    );

    let powershell = generic_ci_block(
        vec![
            "begin", "break", "catch", "class", "continue", "data", "do", "dynamicparam", "else", "elseif",
            "end", "enum", "exit", "filter", "finally", "for", "foreach", "from", "function", "if", "in",
            "param", "process", "return", "switch", "throw", "trap", "try", "until", "using", "var", "while",
            "true", "false", "null",
        ],
        vec!["#"],
        "<#",
        "#>",
    );

    let perl = generic(
        vec![
            "my", "our", "local", "sub", "if", "elsif", "else", "unless", "while", "until", "for", "foreach",
            "do", "last", "next", "redo", "return", "package", "use", "require", "and", "or", "not", "eq", "ne",
            "lt", "gt", "le", "ge", "cmp", "print", "defined", "undef", "ref", "bless", "die", "warn",
        ],
        vec!["#"],
    );

    let lua = generic_block(
        vec![
            "and", "break", "do", "else", "elseif", "end", "false", "for", "function", "goto", "if", "in",
            "local", "nil", "not", "or", "repeat", "return", "then", "true", "until", "while",
        ],
        vec!["--"],
        "--[[",
        "]]",
    );

    let r_lang = generic(
        vec![
            "if", "else", "repeat", "while", "function", "for", "next", "break", "TRUE", "FALSE", "NULL",
            "Inf", "NaN", "NA", "in",
        ],
        vec!["#"],
    );

    let ini = generic(vec![], vec![";", "#"]);

    let batch = generic_ci(
        vec![
            "echo", "set", "if", "else", "for", "goto", "call", "exit", "pause", "rem", "setlocal", "endlocal",
            "shift", "cls",
        ],
        vec!["REM", "::"],
    );

    let yaml: Arc<dyn SyntaxHighlighter> = Arc::new(YamlSyntaxHighlighter);
    let markdown: Arc<dyn SyntaxHighlighter> = Arc::new(MarkdownSyntaxHighlighter);
    let markup: Arc<dyn SyntaxHighlighter> = Arc::new(MarkupSyntaxHighlighter);
    let css: Arc<dyn SyntaxHighlighter> = Arc::new(CssSyntaxHighlighter);

    let mut map = HashMap::new();
    let mut put = |ext: &'static str, highlighter: Arc<dyn SyntaxHighlighter>, display_name: &'static str| {
        map.insert(ext, Language { highlighter, display_name });
    };

    put("java", java, "Java");
    put("c", c_cpp.clone(), "C");
    put("h", c_cpp.clone(), "C");
    put("cpp", c_cpp.clone(), "C++");
    put("cc", c_cpp.clone(), "C++");
    put("cxx", c_cpp.clone(), "C++");
    put("hpp", c_cpp.clone(), "C++");
    put("hh", c_cpp.clone(), "C++");
    put("hxx", c_cpp, "C++");
    put("cs", csharp, "C#");
    put("js", javascript.clone(), "JavaScript");
    put("mjs", javascript.clone(), "JavaScript");
    put("cjs", javascript.clone(), "JavaScript");
    put("jsx", javascript, "JavaScript");
    put("ts", typescript.clone(), "TypeScript");
    put("tsx", typescript, "TypeScript");
    put("py", python.clone(), "Python");
    put("pyw", python, "Python");
    put("go", go, "Go");
    put("rs", rust, "Rust");
    put("kt", kotlin.clone(), "Kotlin");
    put("kts", kotlin, "Kotlin");
    put("swift", swift, "Swift");
    put("php", php, "PHP");
    put("rb", ruby, "Ruby");
    put("sql", sql, "SQL");
    put("json", json, "JSON");
    put("yml", yaml.clone(), "YAML");
    put("yaml", yaml, "YAML");
    put("sh", shell.clone(), "Shell Script");
    put("bash", shell.clone(), "Shell Script");
    put("zsh", shell, "Shell Script");
    put("ps1", powershell, "PowerShell");
    put("md", markdown.clone(), "Markdown");
    put("markdown", markdown, "Markdown");
    put("html", markup.clone(), "HTML");
    put("htm", markup.clone(), "HTML");
    put("xhtml", markup.clone(), "HTML");
    put("xml", markup, "XML");
    put("css", css, "CSS");
    put("pl", perl.clone(), "Perl");
    put("pm", perl, "Perl");
    put("lua", lua, "Lua");
    put("r", r_lang, "R");
    put("ini", ini.clone(), "INI");
    put("cfg", ini.clone(), "INI");
    put("properties", ini.clone(), "INI");
    put("conf", ini, "INI");
    put("bat", batch.clone(), "Batch");
    put("cmd", batch, "Batch");

    map
}

[(line_comment) (block_comment)] @comment
[(string_literal) (multiline_string_literal) (character_literal)] @string
(string_content) @string
[(number_literal) (float_literal)] @number
((identifier) @number (#match? @number "^(true|false|null)$"))
(function_declaration name: (identifier) @function)
(class_declaration name: (identifier) @type)
(object_declaration (identifier) @type)
(user_type (identifier) @type)
(call_expression (identifier) @function)
(call_expression (navigation_expression (identifier) @function .))
(parameter (identifier) @variable.parameter)
(annotation) @attribute
(label) @label
["abstract" "annotation" "as" "by" "catch" "class" "companion" "const" "constructor" "crossinline" "data" "do" "else" "enum" "external" "final" "finally" "for" "fun" "get" "if" "import" "in" "infix" "init" "inline" "inner" "interface" "internal" "is" "lateinit" "noinline" "object" "open" "operator" "out" "override" "package" "private" "protected" "public" "return" "sealed" "set" "super" "suspend" "tailrec" "this" "throw" "try" "typealias" "val" "var" "vararg" "when" "where" "while"
] @keyword
[(class_modifier) (function_modifier) (inheritance_modifier) (member_modifier) (parameter_modifier) (platform_modifier) (property_modifier) (reification_modifier) (variance_modifier) (visibility_modifier)] @keyword

(line_comment) @annotation
(block_comment) @annotation

(interface_declaration
    "interface" @context
    name: (identifier) @name) @item

(enum_declaration
    "enum" @context
    name: (identifier) @name) @item

(enum_field_definition
    name: (identifier) @name) @item

(type_declaration
    "type" @context
    name: (identifier) @name) @item

(struct_declaration
    ["struct" "union"] @context
    name: (identifier) @name) @item

(function_declaration
    "fn" @context
    name: (identifier) @name
    signature: (signature
        parameters: (parameter_list
            "("
            ")"))) @item
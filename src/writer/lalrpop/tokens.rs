pub fn add_tokens(tokens: &mut Vec<String>) {
    // LINE TERMINATORS AND WHITESPACE
    tokens.push("LINE_TERMINATOR = \"\\r\\n|\\r|\\n\"".to_string());
    tokens.push("LINE_TEXT = \"[^\\r\\n]*\"".to_string());
    tokens.push("WHITE_SPACE = \"[ \\t\\f\\r\\n]+\"".to_string());

    // COMMENTS
    tokens.push("SINGLE_LINE_NOTE = \"//[^\r\n]*\"".to_string());
    tokens.push("MULTILINE_NOTE = \"/\\*\\*([^*]|(\\*+[^*/]))*\\*+/\"".to_string());
    tokens.push("REGULAR_COMMENT = \"/\\*([^*]|(\\*+[^*/]))*\\*+/\"".to_string());

    // COMMENT TEXT & COMMENT LINE TEXT
    tokens.push("COMMENT_TEXT = \"([^*]|(\\*+[^*/]))*\"".to_string());
    tokens.push("COMMENT_LINE_TEXT = \"[^*]*(\\*+[^*/][^*]*)*\"".to_string());

    // NAME: Either a BASIC_NAME or an UNRESTRICTED_NAME
    tokens.push("NAME = \"{BASIC_NAME}|{UNRESTRICTED_NAME}\"".to_string());

    // BASIC_NAME: Starts with an alphabetic character or underscore, followed by name characters
    tokens.push("BASIC_NAME = \"{BASIC_INITIAL_CHARACTER}{BASIC_NAME_CHARACTER}*\"".to_string());

    // UNRESTRICTED_NAME: Single-quoted sequence with allowed characters or escape sequences
    tokens.push("UNRESTRICTED_NAME = \"'[^{\\\\']*(\\\\.)*[^{\\\\']*'\"".to_string());

    // BASIC_INITIAL_CHARACTER: Alphabetic or underscore
    tokens.push("BASIC_INITIAL_CHARACTER = \"[a-zA-Z_]\"".to_string());

    // BASIC_NAME_CHARACTER: Alphabetic, underscore, or decimal digit
    tokens.push("BASIC_NAME_CHARACTER = \"[a-zA-Z_0-9]\"".to_string());

    // ALPHABETIC_CHARACTER: Any letter A-Z or a-z
    tokens.push("ALPHABETIC_CHARACTER = \"[a-zA-Z]\"".to_string());

    // DECIMAL_DIGIT: Any digit 0-9
    tokens.push("DECIMAL_DIGIT = \"[0-9]\"".to_string());

    // NAME_CHARACTER: Any printable character except backslash or single quote
    tokens.push("NAME_CHARACTER = \"[^\\\\']\"".to_string());

    // ESCAPE_SEQUENCE: Backslash followed by any character (excluding newlines)
    tokens.push("ESCAPE_SEQUENCE = \"\\\\.\"".to_string());

    // DECIMAL_VALUE: One or more decimal digits
    tokens.push("DECIMAL_VALUE = \"[0-9]+\"".to_string());

    // EXPONENTIAL_VALUE: A decimal value followed by optional exponent
    tokens.push("EXPONENTIAL_VALUE = \"{DECIMAL_VALUE}([eE][+-]?{DECIMAL_VALUE})?\"".to_string());

    // STRING_VALUE: Double-quoted sequence of characters or escape sequences
    tokens.push("STRING_VALUE = \"\\\"([^\\\"\\\\]|\\\\.)*\\\"\"".to_string());

    // STRING_CHARACTER: Any printable character except backslash or double quote
    tokens.push("STRING_CHARACTER = \"[^\\\\\\\"]\"".to_string());

    // Operators and keywords that have multiple representations
    tokens.push("TYPED_BY = \":|typed by\"".to_string());
    tokens.push("SPECIALIZES = \":>|specializes\"".to_string());
    tokens.push("SUBSETS = \":>|subsets\"".to_string());
    tokens.push("REFERENCES = \"::>|references\"".to_string());
    tokens.push("REDEFINES = \":>>|redefines\"".to_string());
    tokens.push("CONJUGATES = \"~|conjugates\"".to_string());
}

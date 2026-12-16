# Cerde lexical rules

Source is UTF-8. Tokens cover the entire input in order. Lengths and
literal suffix offsets count bytes from each token's start. An absent suffix
starts at the end. Only the cursor emits a zero-length EOF token.

## Whitespace and comments

Each run of Unicode Pattern_White_Space (U+0009 through U+000D, U+0020,
U+0085, U+200E, U+200F, U+2028 and U+2029) forms one token.
LF, CR and CRLF end lines. Other whitespace does not end a line.
A line comment begins with `//` and stops before the line ending or at EOF.
Block comments nest. Each `/*` opens a level and each `*/` closes one,
even within quoted text inside a comment. The outer comment and its contents
form one token. At EOF any open level makes that token unterminated
(`terminated: false`).

~~~cerde
/* outer /* inner */ still outer */ int x = 1;
/* outer /* inner */ // missing outer closer
~~~

## Names and punctuation

Identifiers start with underscore or Unicode XID_Start and continue with
XID_Continue, using the compiler's locked unicode-ident version. For example,
`_2` and `café` are names. `2x` is a number with a suffix. There is no emoji
exception. In `x🙂`, the face is a separate unknown scalar. Keywords such as
`mut` remain identifiers until parsing.

Each character below forms one token. The parser recognizes combinations
such as `::` only when adjacent. Each otherwise unrecognized scalar is
one unknown token.

~~~text
; , . ( ) { } [ ] : = < > - + & | * / ^ % @ # ~ ? $ !
~~~

For example, `!=` produces `Bang` followed by `Eq`. Grammar and operator
meanings remain open.

## Numbers

Integers use ASCII decimal digits or a lowercase prefix (`0b` binary,
`0o` octal, `0x` hexadecimal with either case for A through F).
Every digit run requires at least one digit. A single underscore may
separate two digits in the same run. Decimal floats require a decimal
integer part and a fraction or exponent. A fraction begins with a dot
immediately followed by a decimal digit. An exponent begins with `e` or
`E`, an optional sign and decimal digits. A leading sign is separate.
No suffix is legal in this initial subset.

~~~cerde
int n = 0xCA_FE; // valid
1.25e-2          // valid float
0b102 0x 1__2 1e+ 12u8 // invalid numbers
1.x              // integer, dot, name
~~~

For recovery, digit runs consume all ASCII decimal digits and underscores,
even misplaced ones, plus hexadecimal letters in base 16. A decimal
exponent marker always takes priority over a suffix. An immediately
following identifier is retained as a numeric suffix. A prefixed integer
with no digit valid in its base sets `empty_int`. A missing exponent digit
sets `empty_exponent`. Later validation must check the spelling, including
digit ranges, separators and suffixes, even when both flags are clear.

## Strings and characters

Double quotes enclose strings. Single quotes enclose exactly one Unicode
scalar after escape decoding. Only `\\`, `\"`, `\'`, `\n`, `\r`, `\t` and
`\0` are allowed escapes. Quoted tokens never absorb suffixes.
The scanner consumes a backslash and the next scalar together unless
at a line ending or EOF. Either boundary ends an unfinished token with
`terminated: false` and leaves any line ending for whitespace scanning.
Later validation checks escapes and character count.

~~~cerde
"hello\n" 'é' '\'' // valid
'' 'ab' "\q"       // invalid
"unfinished
int next = 1;      // scanning resumes here
~~~

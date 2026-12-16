use super::*;
use Base::*;
use LiteralKind::*;
use TokenKind::*;

fn scan(source: &str) -> Vec<(TokenKind, &str)> {
    let mut cursor = Cursor::new(source);
    let mut rest = source;
    let mut result = Vec::new();
    for token in tokenize(source) {
        let direct = cursor.advance_token();
        assert_eq!((direct.kind, direct.len), (token.kind, token.len));
        assert!(token.len > 0);
        let (text, tail) = rest.split_at(token.len);
        if let Literals { suffix_start, .. } = token.kind {
            assert!(text.is_char_boundary(suffix_start));
        }
        result.push((token.kind, text));
        rest = tail;
        assert_eq!(cursor.as_str(), rest);
    }
    assert!(rest.is_empty());
    for _ in 0..2 {
        let end = cursor.advance_token();
        assert_eq!((end.kind, end.len), (Eof, 0));
    }
    result
}

fn literal(kind: LiteralKind, suffix_start: usize) -> TokenKind {
    Literals { kind, suffix_start }
}

#[test]
fn readme_example() {
    let source = include_str!("../../../README.md")
        .split_once("```cerde\n")
        .unwrap()
        .1
        .split_once("```")
        .unwrap()
        .0;
    let kinds = scan(source)
        .into_iter()
        .map(|(kind, _)| format!("{kind:?}"))
        .collect::<Vec<_>>()
        .join(" ");
    expect_test::expect![[r#"Ident Whitespace Ident OpenParen CloseParen Whitespace OpenBrace Whitespace Ident Whitespace Ident Whitespace Eq Whitespace Literals { kind: Int { base: Decimal, empty_int: false }, suffix_start: 2 } Semi Whitespace Ident Whitespace Ident Whitespace Ident Whitespace Eq Whitespace Literals { kind: Int { base: Decimal, empty_int: false }, suffix_start: 1 } Semi Whitespace Ident Whitespace Eq Whitespace Ident Semi Whitespace Ident OpenParen Ident CloseParen Semi Whitespace CloseBrace Whitespace"#]].assert_eq(&kinds);
}

#[test]
fn trivia_and_slashes() {
    assert_eq!(
        scan("/ //é\r\n/* inner */x//\ry//end"),
        [
            (Slash, "/"),
            (Whitespace, " "),
            (LineComment, "//é"),
            (Whitespace, "\r\n"),
            (BlockComment { terminated: true }, "/* inner */"),
            (Ident, "x"),
            (LineComment, "//"),
            (Whitespace, "\r"),
            (Ident, "y"),
            (LineComment, "//end")
        ]
    );
    for text in ["/*", "/*/", "/*ø\n*", "/* /* */", "/* /* unfinished"] {
        assert_eq!(scan(text), [(BlockComment { terminated: false }, text)]);
    }
}

#[test]
fn identifiers_and_recovery() {
    assert!(scan("").is_empty());
    assert!(is_ident("_界2"));
    assert!(!is_ident("a🙂"));
    assert_eq!(
        scan("é\u{301}🙂_界2::\0\u{2028}"),
        [
            (Ident, "é\u{301}"),
            (Unknown, "🙂"),
            (Ident, "_界2"),
            (Colon, ":"),
            (Colon, ":"),
            (Unknown, "\0"),
            (Whitespace, "\u{2028}")
        ]
    );
}

#[test]
fn numbers() {
    for (body, suffix, base, empty_int) in [
        ("0b10_1", "", Binary, false),
        ("0o77", "", Octal, false),
        ("0xFe", "u8", Hexadecimal, false),
        ("0x", "", Hexadecimal, true),
        ("0b_2", "", Binary, true),
        ("0o8", "", Octal, true),
        ("0b12", "", Binary, false),
        ("12", "µ", Decimal, false),
        ("1__0", "", Decimal, false),
    ] {
        let text = format!("{body}{suffix}");
        assert_eq!(
            scan(&text),
            [(literal(Int { base, empty_int }, body.len()), text.as_str())]
        );
    }
    for (body, suffix, empty_exponent) in [
        ("1.2", "f32", false),
        ("1E-2", "", false),
        ("1.2e+3", "", false),
        ("2e", "", true),
        ("3e+_", "λ", true),
    ] {
        let text = format!("{body}{suffix}");
        assert_eq!(
            scan(&text),
            [(
                literal(
                    Float {
                        base: Decimal,
                        empty_exponent
                    },
                    body.len()
                ),
                text.as_str()
            )]
        );
    }
    let one = literal(
        Int {
            base: Decimal,
            empty_int: false,
        },
        1,
    );
    assert_eq!(
        scan("1.x .1"),
        [
            (one, "1"),
            (Dot, "."),
            (Ident, "x"),
            (Whitespace, " "),
            (Dot, "."),
            (one, "1")
        ]
    );
}

#[test]
fn quotes() {
    for text in ["'é'", r"'\''", "''", "'ab'"] {
        assert_eq!(
            scan(text),
            [(literal(Char { terminated: true }, text.len()), text)]
        );
    }
    for text in [r#""a\"b""#, r#""\q""#] {
        assert_eq!(
            scan(text),
            [(literal(Str { terminated: true }, text.len()), text)]
        );
    }
    assert_eq!(
        scan("\"é\\\r\n'x\n;"),
        [
            (literal(Str { terminated: false }, 4), "\"é\\"),
            (Whitespace, "\r\n"),
            (literal(Char { terminated: false }, 2), "'x"),
            (Whitespace, "\n"),
            (Semi, ";")
        ]
    );
    assert_eq!(
        scan("'\\"),
        [(literal(Char { terminated: false }, 2), "'\\")]
    );
}

#[test]
fn nested_comments() {
    let comment = "/* α /* /*β*/ */ γ */";
    assert_eq!(
        scan(&format!("{comment}x/**/")),
        [
            (BlockComment { terminated: true }, comment),
            (Ident, "x"),
            (BlockComment { terminated: true }, "/**/"),
        ]
    );
}

#[test]
fn additional_punctuation() {
    assert_eq!(
        scan("@#~?$!="),
        [
            (At, "@"),
            (Pound, "#"),
            (Tilde, "~"),
            (Question, "?"),
            (Dollar, "$"),
            (Bang, "!"),
            (Eq, "=")
        ]
    );
}

fn check_main(source: &str, body: &[(TokenKind, &str)]) {
    let mut tokens = scan(source);
    tokens.retain(|(kind, _)| *kind != Whitespace);
    let mut expected = vec![
        (Ident, "int"),
        (Ident, "main"),
        (OpenParen, "("),
        (CloseParen, ")"),
        (OpenBrace, "{"),
    ];
    expected.extend_from_slice(body);
    expected.push((CloseBrace, "}"));
    assert_eq!(tokens, expected);
}

fn decimal(text: &str) -> (TokenKind, &str) {
    (
        literal(
            Int {
                base: Decimal,
                empty_int: false,
            },
            text.len(),
        ),
        text,
    )
}

#[test]
fn return_42() {
    check_main(
        include_str!("../../../tests/fixtures/return_42.cerde"),
        &[(Ident, "return"), decimal("42"), (Semi, ";")],
    );
}

#[test]
fn mutable_local() {
    check_main(
        include_str!("../../../tests/fixtures/mutable_local.cerde"),
        &[
            (Ident, "int"),
            (Ident, "value"),
            (Eq, "="),
            decimal("42"),
            (Semi, ";"),
            (Ident, "mut"),
            (Ident, "int"),
            (Ident, "counter"),
            (Eq, "="),
            decimal("0"),
            (Semi, ";"),
            (Ident, "counter"),
            (Eq, "="),
            (Ident, "value"),
            (Semi, ";"),
            (Ident, "return"),
            (Ident, "counter"),
            (Semi, ";"),
        ],
    );
}

#[test]
fn immutable_assignment() {
    check_main(
        include_str!("../../../tests/fixtures/immutable_assignment.cerde"),
        &[
            (Ident, "int"),
            (Ident, "counter"),
            (Eq, "="),
            decimal("0"),
            (Semi, ";"),
            (Ident, "counter"),
            (Eq, "="),
            decimal("42"),
            (Semi, ";"),
            (Ident, "return"),
            (Ident, "counter"),
            (Semi, ";"),
        ],
    );
}

#[test]
fn missing_paren() {
    let source = include_str!("../../../tests/fixtures/missing_paren.cerde");
    assert_eq!(
        scan(source),
        [
            (Ident, "int"),
            (Whitespace, " "),
            (Ident, "main"),
            (OpenParen, "("),
            (Whitespace, " "),
            (OpenBrace, "{"),
            (Whitespace, "\n    "),
            (Ident, "return"),
            (Whitespace, " "),
            decimal("42"),
            (Semi, ";"),
            (Whitespace, "\n"),
            (CloseBrace, "}"),
            (Whitespace, "\n"),
        ]
    );
}

#[test]
fn empty_hex() {
    let empty = literal(
        Int {
            base: Hexadecimal,
            empty_int: true,
        },
        2,
    );
    check_main(
        include_str!("../../../tests/fixtures/empty_hex.cerde"),
        &[
            (Ident, "int"),
            (Ident, "café_count"),
            (Eq, "="),
            (empty, "0x"),
            (Semi, ";"),
            (Ident, "return"),
            (Ident, "café_count"),
            (Semi, ";"),
        ],
    );
}

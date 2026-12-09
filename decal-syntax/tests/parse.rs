use decal_syntax::{
    CtrlExpr,
    ElseBranch,
    NodeBody,
    NodeChild,
    SceneTree,
    text::{
        TextSpanItem,
        TextSpans,
    },
};
use proc_macro2::TokenStream;
use quote::ToTokens;
use std::str::FromStr;
use syn::parse_str;

fn parse(src: &str) -> SceneTree {
    parse_str::<SceneTree>(src).unwrap_or_else(|err| panic!("failed to parse `{src}`: {err}"))
}

fn parse_err(src: &str) -> String {
    match parse_str::<SceneTree>(src) {
        Ok(_) => panic!("expected `{src}` to fail during parsing"),
        Err(err) => err.to_string(),
    }
}

/// Parsing must preserve every token.
fn assert_lossless(src: &str) {
    let expected = TokenStream::from_str(src).unwrap().to_string();
    let actual = parse(src).to_token_stream().to_string();
    assert_eq!(actual, expected, "parsed value of `{src}`");
}

#[test]
fn visits_every_construct() {
    for src in [
        "Block",
        "Block {}",
        "Text()",
        r#"Text("a", ) .color(rgb(0x0),).size(1, 2)"#,
        r#"Column { Text("a") Row {} .gap(1) }.padding(8)"#,
        "Row(1, 2) { Image(src, 1.0, 2.0) }",
        "Block { Snippet { let x = 1; x + 1; } Snippet(arg) {} .ignored() }",
        "Block { Scene(other) Scene(x) {} }",
        "Block { if a { Row {} } else if let Some(b) = c { Row {} } else { Column {} } }",
        "Block { if a {} else { if b {} } }",
        r#"Block { match x { 0 => Text("0"), 1 | 2 if y => if z {} _ => Row {} } }"#,
        "Block { match x { | A | B => Row {}, } }",
        "Block { match x { A => if y {}, B => Row {} } }",
        "Block { 'outer: for (a, b) in pairs { break 'outer; } for x in 0..3 {} }",
        "Block { 'n: while c { break; } while let Some(x) = it.next() {} }",
        "Block { 'm: loop { break 'm; } loop {} }",
    ] {
        assert_lossless(src);
    }
}

#[test]
fn optional_delimiters() {
    let tree = parse("Block");
    assert!(tree.root.paren_token.is_none());
    assert!(tree.root.body.is_none());

    let tree = parse("Text()");
    assert!(tree.root.paren_token.is_some());
    assert!(tree.root.args.is_empty());

    let tree = parse("Block {}");
    let Some(NodeBody::Children(children)) = &tree.root.body else {
        panic!("expected children");
    };

    assert!(children.items.is_empty());
}

#[test]
fn distinguishes_else_if_from_else_block() {
    let else_branch = |src: &str| {
        let tree = parse(src);
        let Some(NodeChild::CtrlExpr(CtrlExpr::If(expr))) = tree.root.children().first().cloned()
        else {
            panic!("expected an if expression");
        };
        expr.else_branch.map(|(_, branch)| branch)
    };

    assert!(matches!(
        else_branch("Block { if a {} else if b {} }"),
        Some(ElseBranch::If(_))
    ));

    let Some(ElseBranch::Else(children)) = else_branch("Block { if a {} else { if b {} } }") else {
        panic!("expected children");
    };
    assert!(!children.items.is_empty());
    assert!(else_branch("Block { if a {} }").is_none());
}

#[test]
fn snippet_body() {
    let tree = parse("Block { Snippet { let a = 1; let b = a; } }");
    let Some(NodeChild::Node(snippet)) = tree.root.children().first() else {
        panic!("expected a snippet node");
    };
    assert!(snippet.is_snippet());
    assert!(snippet.children().is_empty());
    let Some(NodeBody::Snippet(block)) = &snippet.body else {
        panic!("expected a snippet body");
    };
    assert_eq!(block.stmts.len(), 2);
}

#[test]
fn match_arm_commas() {
    let tree = parse(r#"Block { match x { 0 => Text("a"), 1 => if y {} 2 => Row {} } }"#);
    let Some(NodeChild::CtrlExpr(CtrlExpr::Match(expr))) = tree.root.children().first() else {
        panic!("expected a match expression");
    };
    let commas = expr
        .arms
        .iter()
        .map(|arm| arm.comma.is_some())
        .collect::<Vec<_>>();
    assert_eq!(commas, [true, false, false]);
    assert!(expr.arms[0].requires_comma());
    assert!(!expr.arms[1].requires_comma());
}

#[test]
fn labeled_loops() {
    let tree = parse("Block { 'a: for x in y {} 'b: while c {} 'c: loop {} }");
    let kinds = tree
        .root
        .children()
        .iter()
        .map(|child| match child {
            NodeChild::CtrlExpr(CtrlExpr::ForLoop(expr)) => expr.label.is_some(),
            NodeChild::CtrlExpr(CtrlExpr::While(expr)) => expr.label.is_some(),
            NodeChild::CtrlExpr(CtrlExpr::Loop(expr)) => expr.label.is_some(),
            _ => false,
        })
        .collect::<Vec<_>>();
    assert_eq!(kinds, [true, true, true]);
}

#[test]
fn reports_errors() {
    assert!(
        parse_err("Block { Spaghetti {} }")
            .starts_with("`Spaghetti` is not a valid node. Expected one of")
    );

    assert_eq!(
        parse_err(r#"Block { Text("a") { Row {} } }"#),
        "this node cannot contain children"
    );

    assert_eq!(
        parse_err("Block { Scene(a) { Row {} } }"),
        "`Scene` node cannot contain children"
    );

    assert_eq!(
        parse_err("Block { Scene(a, b) }"),
        "`Scene` node expects a single argument"
    );

    assert_eq!(
        parse_err("Block { Snippet() }"),
        "unexpected end of input, expected `{` after the `Snippet` node"
    );

    assert_eq!(
        parse_err(r#"Block { match x { 0 => Text("a") 1 => Row {} } }"#),
        "expected `,`"
    );

    assert_eq!(
        parse_err("Block { 35 }"),
        "unexpected token: not a control expression or a valid node"
    );

    assert_eq!(parse_err("Row {} Column {}"), "unexpected token");
}

#[test]
fn parses_text_spans() {
    let spans: TextSpans =
        parse_str(r#"owner, "/", (repo, { weight: FontWeight::Bold, size: 2.0 }),"#).unwrap();
    let styles = spans
        .items
        .iter()
        .map(|item| match item {
            TextSpanItem::Plain(_) => 0,
            TextSpanItem::Styled(span) => span.styles.len(),
        })
        .collect::<Vec<_>>();
    assert_eq!(styles, [0, 0, 2]);

    let src = r#"a, (b, { c: d })"#;
    let spans: TextSpans = parse_str(src).unwrap();
    assert_eq!(
        spans.to_token_stream().to_string(),
        TokenStream::from_str(src).unwrap().to_string()
    );
}

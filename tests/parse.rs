use speculoos::prelude::*;
use tree_sitter::{Parser, Tree};

use tree_sitter_rust_struct::{SourceFile, VisibilityModifier};

#[test]
fn test_parse_const_item() {
    let tree = tree_sitter_parse(
        r#"
            pub const TIPS: &[&str] = &[
                "Click on any AST node with a '+' to expand it",

                "Hovering over a node highlights the \
                corresponding location in the source code",

                "Shift click on an AST node to expand the whole subtree",
            ];
        "#,
    );
    let source_file = SourceFile::from(tree.root_node());
    assert_that(&source_file.shebang).is_none();
    assert_that(&source_file.statements).has_length(1);
    let const_item = source_file.statements[0].as_const_item();
    assert_that(&const_item.visibility_modifier)
        .is_some()
        .is_equal_to(VisibilityModifier::Public);
    let type_ = const_item.type_.as_reference_type();
}

fn tree_sitter_parse(text: &str) -> Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .unwrap();
    parser.parse(text, None).unwrap()
}

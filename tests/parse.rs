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
    assert_that(&type_.lifetime).is_none();
    assert_that(&type_.mutable_specifier).is_none();
    let type_ = type_.type_.as_slice_type();
    let type_ = type_.type_.as_reference_type();
    let _ = type_.type_.as_primitive_type();
    let initializer = const_item.initializer.as_ref().unwrap();
    let expression = initializer.expression.as_reference_expression();
    assert_that(&expression.raw_or_mut).is_none();
    let expression = expression.expression.as_array_expression();
    assert_that(&expression.elements).has_length(3);
    let _ = expression.elements[0].as_string_literal();
    let _ = expression.elements[1].as_string_literal();
    let _ = expression.elements[2].as_string_literal();
}

fn tree_sitter_parse(text: &str) -> Tree {
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .unwrap();
    parser.parse(text, None).unwrap()
}

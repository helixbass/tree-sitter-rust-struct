use squalid::_d;
use tree_sitter::Node;

#[derive(Debug)]
pub struct SourceFile {
    pub shebang: Option<Shebang>,
    pub statements: Vec<Statement>,
}

impl<'a> From<Node<'a>> for SourceFile {
    fn from(value: Node<'a>) -> Self {
        if value.child_count() == 0 {
            return Self {
                shebang: None,
                statements: _d(),
            };
        }

        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let first_child = children.next().unwrap();
        match first_child.kind() {
            "shebang" => Self {
                shebang: Some(Shebang),
                statements: children.map(Into::into).collect(),
            },
            _ => Self {
                shebang: None,
                statements: [first_child]
                    .into_iter()
                    .chain(children)
                    .map(Into::into)
                    .collect(),
            },
        }
    }
}

#[derive(Debug)]
pub struct Shebang;

#[derive(Debug)]
pub enum Statement {
    // Expression(ExpressionStatement),
    Declaration(DeclarationStatement),
}

impl Statement {
    pub fn as_declaration(&self) -> &DeclarationStatement {
        match self {
            Self::Declaration(declaration) => declaration,
            _ => panic!("expected declaration"),
        }
    }

    pub fn as_const_item(&self) -> &ConstItem {
        self.as_declaration().as_const_item()
    }
}

impl<'a> From<Node<'a>> for Statement {
    fn from(value: Node<'a>) -> Self {
        match value.kind() {
            "const_item" => ConstItem::from(value).into(),
            _ => unimplemented!(),
        }
    }
}

impl From<DeclarationStatement> for Statement {
    fn from(value: DeclarationStatement) -> Self {
        Self::Declaration(value)
    }
}

impl From<ConstItem> for Statement {
    fn from(value: ConstItem) -> Self {
        Self::Declaration(value.into())
    }
}

// pub struct ExpressionStatement {
//     pub expression: Expression,
//     pub semicolon: Option<Semicolon>,
// }

#[derive(Debug)]
pub enum DeclarationStatement {
    ConstItem(ConstItem),
}

impl DeclarationStatement {
    pub fn as_const_item(&self) -> &ConstItem {
        match self {
            Self::ConstItem(const_item) => const_item,
            _ => panic!("expected const item"),
        }
    }
}

impl From<ConstItem> for DeclarationStatement {
    fn from(value: ConstItem) -> Self {
        Self::ConstItem(value)
    }
}

#[derive(Debug)]
pub struct ConstItem {
    pub visibility_modifier: Option<VisibilityModifier>,
    pub const_: Const,
    pub name: Identifier,
    pub colon: Colon,
    pub type_: Type,
    pub initializer: Option<Initializer>,
    pub semicolon: Semicolon,
}

impl<'a> From<Node<'a>> for ConstItem {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "const_item");

        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let first_child = children.next().unwrap();
        let visibility_modifier = match first_child.kind() {
            "visibility_modifier" => Some(first_child.into()),
            _ => None,
        };
        let const_ = match visibility_modifier.as_ref() {
            Some(_) => {
                let const_ = children.next().unwrap();
                assert_eq!(const_.kind(), "const");
                const_.into()
            }
            None => {
                assert_eq!(first_child.kind(), "const");
                first_child.into()
            }
        };
        let name = children.next().unwrap().into();
        let colon = children.next().unwrap().into();
        let type_ = children.next().unwrap().into();
        let next_child = children.next().unwrap();
        let initializer = match next_child.kind() {
            "=" => Some(Initializer {
                equals: next_child.into(),
                expression: children.next().unwrap().into(),
            }),
            _ => None,
        };
        let semicolon = children.next().unwrap().into();
        assert!(children.next().is_none());

        Self {
            visibility_modifier,
            const_,
            name,
            colon,
            type_,
            initializer,
            semicolon,
        }
    }
}

#[derive(Debug)]
pub struct Ampersand;

impl<'a> From<Node<'a>> for Ampersand {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "&");

        Self
    }
}

#[derive(Debug)]
pub struct Colon;

impl<'a> From<Node<'a>> for Colon {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), ":");

        Self
    }
}

#[derive(Debug)]
pub struct Const;

impl<'a> From<Node<'a>> for Const {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "const");

        Self
    }
}

#[derive(Debug)]
pub struct DoubleQuote;

impl<'a> From<Node<'a>> for DoubleQuote {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "\"");

        Self
    }
}

#[derive(Debug)]
pub struct Equals;

impl<'a> From<Node<'a>> for Equals {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "=");

        Self
    }
}

#[derive(Debug)]
pub struct LeftSquareBracket;

impl<'a> From<Node<'a>> for LeftSquareBracket {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "[");

        Self
    }
}

#[derive(Debug)]
pub struct Mut;

impl<'a> From<Node<'a>> for Mut {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "mut");

        Self
    }
}

#[derive(Debug)]
pub struct RightSquareBracket;

impl<'a> From<Node<'a>> for RightSquareBracket {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "]");

        Self
    }
}

#[derive(Debug)]
pub struct Semicolon;

impl<'a> From<Node<'a>> for Semicolon {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), ";");

        Self
    }
}

#[derive(Debug)]
pub struct SingleQuote;

impl<'a> From<Node<'a>> for SingleQuote {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "'");

        Self
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum VisibilityModifier {
    Public,
}

impl<'a> From<Node<'a>> for VisibilityModifier {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let first_child = children.next().unwrap();

        match first_child.kind() {
            "pub" => Self::Public,
            _ => unimplemented!(),
        }
    }
}

#[derive(Debug)]
pub enum Type {
    PrimitiveType(PrimitiveType),
    ReferenceType(ReferenceType),
    SliceType(SliceType),
}

impl Type {
    pub fn as_primitive_type(&self) -> &PrimitiveType {
        match self {
            Self::PrimitiveType(primitive_type) => primitive_type,
            _ => panic!("expected primitive type"),
        }
    }

    pub fn as_reference_type(&self) -> &ReferenceType {
        match self {
            Self::ReferenceType(reference_type) => reference_type,
            _ => panic!("expected reference type"),
        }
    }

    pub fn as_slice_type(&self) -> &SliceType {
        match self {
            Self::SliceType(slice_type) => slice_type,
            _ => panic!("expected slice type"),
        }
    }
}

impl From<PrimitiveType> for Type {
    fn from(value: PrimitiveType) -> Self {
        Self::PrimitiveType(value)
    }
}

impl From<ReferenceType> for Type {
    fn from(value: ReferenceType) -> Self {
        Self::ReferenceType(value)
    }
}

impl From<SliceType> for Type {
    fn from(value: SliceType) -> Self {
        Self::SliceType(value)
    }
}

impl<'a> From<Node<'a>> for Type {
    fn from(value: Node<'a>) -> Self {
        match value.kind() {
            "array_type" => array_type_or_slice_type(value),
            "primitive_type" => PrimitiveType::from(value).into(),
            "reference_type" => ReferenceType::from(value).into(),
            _ => unimplemented!(),
        }
    }
}

#[derive(Debug)]
pub struct PrimitiveType;

impl<'a> From<Node<'a>> for PrimitiveType {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "primitive_type");

        Self
    }
}

#[derive(Debug)]
pub struct ReferenceType {
    pub ampersand: Ampersand,
    pub lifetime: Option<Lifetime>,
    pub mutable_specifier: Option<MutableSpecifier>,
    pub type_: Box<Type>,
}

impl<'a> From<Node<'a>> for ReferenceType {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let ampersand = children.next().unwrap().into();
        let next_child = children.next().unwrap();
        let lifetime = match next_child.kind() {
            "lifetime" => Some(next_child.into()),
            _ => None,
        };
        let next_child = match lifetime.as_ref() {
            Some(_) => children.next().unwrap(),
            None => next_child,
        };
        let mutable_specifier = match next_child.kind() {
            "mutable_specifier" => Some(next_child.into()),
            _ => None,
        };
        let next_child = match mutable_specifier.as_ref() {
            Some(_) => children.next().unwrap(),
            None => next_child,
        };
        let type_ = next_child.into();
        assert!(children.next().is_none());

        Self {
            ampersand,
            lifetime,
            mutable_specifier,
            type_: Box::new(type_),
        }
    }
}

#[derive(Debug)]
pub struct SliceType {
    pub left_square_bracket: LeftSquareBracket,
    pub type_: Box<Type>,
    pub right_square_bracket: RightSquareBracket,
}

fn array_type_or_slice_type(value: Node<'_>) -> Type {
    assert_eq!(value.kind(), "array_type");

    let mut cursor = value.walk();
    let mut children = value.children(&mut cursor);
    let left_square_bracket = children.next().unwrap().into();
    let type_ = children.next().unwrap().into();
    let next_child = children.next().unwrap();
    match next_child.kind() {
        "]" => {
            let right_square_bracket = next_child.into();
            SliceType {
                left_square_bracket,
                type_: Box::new(type_),
                right_square_bracket,
            }
            .into()
        }
        _ => unimplemented!(),
    }
}

#[derive(Debug)]
pub struct Initializer {
    pub equals: Equals,
    pub expression: Expression,
}

#[derive(Debug)]
pub struct Lifetime {
    pub single_quote: SingleQuote,
    pub identifier: Identifier,
}

impl<'a> From<Node<'a>> for Lifetime {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let single_quote = children.next().unwrap().into();
        let identifier = children.next().unwrap().into();
        assert!(children.next().is_none());

        Self {
            single_quote,
            identifier,
        }
    }
}

#[derive(Debug)]
pub struct MutableSpecifier {
    pub mut_: Mut,
}

impl<'a> From<Node<'a>> for MutableSpecifier {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let mut_ = children.next().unwrap().into();
        assert!(children.next().is_none());

        Self { mut_ }
    }
}

#[derive(Debug)]
pub struct Identifier;

impl<'a> From<Node<'a>> for Identifier {
    fn from(value: Node<'a>) -> Self {
        assert_eq!(value.kind(), "identifier");

        Self
    }
}

#[derive(Debug)]
pub enum Expression {
    ArrayExpression(ArrayExpression),
    ReferenceExpression(ReferenceExpression),
    StringLiteral(StringLiteral),
}

impl Expression {
    pub fn as_array_expression(&self) -> &ArrayExpression {
        match self {
            Self::ArrayExpression(array_expression) => array_expression,
            _ => panic!("expected array expression"),
        }
    }

    pub fn as_reference_expression(&self) -> &ReferenceExpression {
        match self {
            Self::ReferenceExpression(reference_expression) => reference_expression,
            _ => panic!("expected reference expression"),
        }
    }

    pub fn as_string_literal(&self) -> &StringLiteral {
        match self {
            Self::StringLiteral(string_literal) => string_literal,
            _ => panic!("expected string literal"),
        }
    }
}

impl<'a> From<Node<'a>> for Expression {
    fn from(value: Node<'a>) -> Self {
        match value.kind() {
            "array_expression" => ArrayExpression::from(value).into(),
            "reference_expression" => ReferenceExpression::from(value).into(),
            "string_literal" => StringLiteral::from(value).into(),
            _ => unimplemented!(),
        }
    }
}

impl From<ArrayExpression> for Expression {
    fn from(value: ArrayExpression) -> Self {
        Self::ArrayExpression(value)
    }
}

impl From<ReferenceExpression> for Expression {
    fn from(value: ReferenceExpression) -> Self {
        Self::ReferenceExpression(value)
    }
}

impl From<StringLiteral> for Expression {
    fn from(value: StringLiteral) -> Self {
        Self::StringLiteral(value)
    }
}

#[derive(Debug)]
pub struct ArrayExpression {
    pub left_square_bracket: LeftSquareBracket,
    pub elements: Vec<Expression>,
    pub right_square_bracket: RightSquareBracket,
}

impl<'a> From<Node<'a>> for ArrayExpression {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let left_square_bracket = children.next().unwrap().into();

        let mut elements = _d();
        let mut next_child = children.next().unwrap();
        loop {
            match next_child.kind() {
                "," => {
                    next_child = children.next().unwrap();
                }
                "]" => {
                    let right_square_bracket = next_child.into();

                    assert!(children.next().is_none());

                    return Self {
                        left_square_bracket,
                        elements,
                        right_square_bracket,
                    };
                }
                _ => {
                    elements.push(next_child.into());
                    next_child = children.next().unwrap();
                }
            }
        }
    }
}

#[derive(Debug)]
pub struct ReferenceExpression {
    pub ampersand: Ampersand,
    pub raw_or_mut: Option<RawOrMut>,
    pub expression: Box<Expression>,
}

impl<'a> From<Node<'a>> for ReferenceExpression {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let ampersand = children.next().unwrap().into();
        let next_child = children.next().unwrap();
        let raw_or_mut = match next_child.kind() {
            "raw" => Some(unimplemented!()),
            "mutable_specifier" => Some(next_child.into()),
            _ => None,
        };
        let next_child = match raw_or_mut.as_ref() {
            Some(_) => children.next().unwrap(),
            None => next_child,
        };
        let expression = next_child.into();

        assert!(children.next().is_none());

        Self {
            ampersand,
            raw_or_mut,
            expression: Box::new(expression),
        }
    }
}

#[derive(Debug)]
pub struct StringLiteral {
    pub opening_quote: DoubleQuote,
    pub closing_quote: DoubleQuote,
}

impl<'a> From<Node<'a>> for StringLiteral {
    fn from(value: Node<'a>) -> Self {
        let mut cursor = value.walk();
        let mut children = value.children(&mut cursor);
        let opening_quote = children.next().unwrap().into();
        loop {
            let next_child = children.next().unwrap();
            match next_child.kind() {
                "\"" => {
                    let closing_quote = next_child.into();

                    assert!(children.next().is_none());

                    return Self {
                        opening_quote,
                        closing_quote,
                    };
                }
                _ => {}
            }
        }
    }
}

#[derive(Debug)]
pub enum RawOrMut {
    // TODO: raw
    Mut(MutableSpecifier),
}

impl<'a> From<Node<'a>> for RawOrMut {
    fn from(value: Node<'a>) -> Self {
        match value.kind() {
            "mutable_specifier" => MutableSpecifier::from(value).into(),
            // TODO: this may be unreachable!() (vs unimplemented!()) if raw
            // is actually multiple nodes so requires a construction path other
            // than From<Node>?
            _ => unimplemented!(),
        }
    }
}

impl From<MutableSpecifier> for RawOrMut {
    fn from(value: MutableSpecifier) -> Self {
        Self::Mut(value)
    }
}

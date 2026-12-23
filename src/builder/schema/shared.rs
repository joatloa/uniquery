use crate::node::{IdentifierNode, SchemableIdentifierNode, SqlValue, ValueNode};

pub(super) fn ident(name: impl Into<String>) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

pub(super) fn schemable(name: impl AsRef<str>) -> SchemableIdentifierNode {
    let name = name.as_ref();

    match name.split_once('.') {
        Some((schema, identifier)) => SchemableIdentifierNode {
            schema: Some(ident(schema)),
            identifier: ident(identifier),
        },
        None => SchemableIdentifierNode {
            schema: None,
            identifier: ident(name),
        },
    }
}

pub(super) fn immediate(value: impl Into<String>) -> ValueNode {
    ValueNode {
        value: SqlValue::Text(value.into()),
        immediate: Some(true),
    }
}

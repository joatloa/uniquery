use futures_util::TryStreamExt;
use sqlx::{
    Arguments, Connection, Row,
    error::BoxDynError,
    sqlite::{SqliteArguments, SqliteConnection},
};
use uniquery::{
    builder::query::{InsertQueryBuilder, SelectQueryBuilder},
    compiler::{SqlCompiler, SqliteDialect},
    node::{
        BinaryOperationNode, ColumnNode, IdentifierNode, OperationNode, Operator, OperatorNode,
        PrimitiveValueListNode, ReferenceColumnNode, ReferenceNode, SelectionExpressionNode,
        SelectionNode, SqlValue, TableNode, ValueNode, ValuesItemNode, ValuesNode,
    },
};

fn ident(name: &str) -> IdentifierNode {
    IdentifierNode { name: name.into() }
}

fn table(name: &str) -> TableNode {
    TableNode {
        table: uniquery::node::SchemableIdentifierNode {
            schema: None,
            identifier: ident(name),
        },
    }
}

fn column(name: &str) -> ColumnNode {
    ColumnNode {
        column: ident(name),
    }
}

fn sqlx_args(parameters: &[SqlValue]) -> Result<SqliteArguments<'static>, BoxDynError> {
    let mut args = SqliteArguments::default();
    for value in parameters {
        match value {
            SqlValue::Null => args.add(Option::<String>::None)?,
            SqlValue::Bool(value) => args.add(*value)?,
            SqlValue::Int(value) => args.add(*value)?,
            SqlValue::Float(value) => args.add(*value)?,
            SqlValue::BigInt(value) => args.add(i64::try_from(*value)?)?,
            SqlValue::String(value) => args.add(value.clone())?,
            SqlValue::Bytes(value) => args.add(value.clone())?,
            SqlValue::Array(_) => {
                return Err("SQLite cannot bind SqlValue::Array as a scalar parameter".into());
            }
        }
    }
    Ok(args)
}

#[tokio::main]
async fn main() -> Result<(), BoxDynError> {
    // ---------- Setup
    let mut connection = SqliteConnection::connect("sqlite::memory:").await?;

    sqlx::query(
        "CREATE TABLE people (\
            id INTEGER PRIMARY KEY AUTOINCREMENT, \
            name TEXT NOT NULL, \
            age INTEGER NOT NULL\
        )",
    )
    .execute(&mut connection)
    .await?;

    // ---------- Insert Query
    let insert = InsertQueryBuilder::into(table("people"))
        .columns([column("name"), column("age")])
        .values(ValuesNode {
            values: vec![
                ValuesItemNode::PrimitiveValueList(PrimitiveValueListNode {
                    values: vec![SqlValue::String("Ada".into()), SqlValue::Int(36)],
                }),
                ValuesItemNode::PrimitiveValueList(PrimitiveValueListNode {
                    values: vec![SqlValue::String("Linus".into()), SqlValue::Int(55)],
                }),
            ],
        })
        .into_operation_node();
    let insert: OperationNode = insert.into();

    // Compiled by uniquery's shared SQLite dialect.
    let mut compiler = SqliteDialect::default();
    let compiled = compiler.compile_query(&insert)?;
    println!(
        "{} -- {} parameters",
        compiled.sql,
        compiled.parameters.len()
    );

    // Results
    let inserted = sqlx::query_with(&compiled.sql, sqlx_args(&compiled.parameters)?)
        .execute(&mut connection)
        .await?;
    println!("inserted {} rows", inserted.rows_affected());

    // ---------- Select Query
    let select = SelectQueryBuilder::new()
        .from(table("people").into())
        .select_many([
            SelectionNode {
                selection: SelectionExpressionNode::Column(column("id")),
            },
            SelectionNode {
                selection: SelectionExpressionNode::Column(column("name")),
            },
            SelectionNode {
                selection: SelectionExpressionNode::Column(column("age")),
            },
        ])
        .where_(OperationNode::BinaryOperationNode(BinaryOperationNode {
            left_operand: Box::new(OperationNode::ReferenceNode(ReferenceNode {
                column: ReferenceColumnNode::Column(column("age")),
                table: None,
            })),
            operator: Box::new(OperationNode::OperatorNode(OperatorNode {
                operator: Operator::Gt,
            })),
            right_operand: Box::new(OperationNode::ValueNode(ValueNode {
                value: SqlValue::Int(40),
                immediate: None,
            })),
        }))
        .into_operation_node();
    let select: OperationNode = select.into();

    // Compile the AST once. The resulting template can be reused with
    // different parameter values without walking the AST or generating SQL
    // again.
    let template = compiler.compile_query_template(&select)?;
    println!(
        "{} -- {} parameter slots",
        template.sql(),
        template.parameter_count()
    );

    // Execute the same compiled SQL with different values.
    for minimum_age in [40, 50] {
        let bound = template.bind(vec![SqlValue::Int(minimum_age)])?;
        println!("Results for age > {minimum_age}:");

        let mut rows =
            sqlx::query_with(&bound.sql, sqlx_args(&bound.parameters)?).fetch(&mut connection);
        while let Some(row) = rows.try_next().await? {
            let id: i64 = row.try_get("id")?;
            let name: String = row.try_get("name")?;
            let age: i64 = row.try_get("age")?;
            println!("{id}: {name} ({age})");
        }
    }

    Ok(())
}

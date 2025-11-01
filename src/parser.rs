use crate::types::{Column, Table};
use sqlparser::ast::{ColumnOption, Statement, TableConstraint};
use sqlparser::dialect::GenericDialect;
use sqlparser::parser::Parser;

pub fn parse_ddl(ddl: &str) -> Result<Table, String> {
    let dialect = GenericDialect {};
    let statements =
        Parser::parse_sql(&dialect, ddl).map_err(|e| format!("SQL parse error: {}", e))?;
    if statements.len() != 1 {
        return Err("Expected exactly one SQL statement".into());
    }

    match &statements[0] {
        Statement::CreateTable {
            name,
            columns,
            constraints,
            ..
        } => {
            let table_name = name.0.last().unwrap().value.clone();
            let mut cols = Vec::new();

            // 1. Collect table-level primary keys
            let mut pk_columns: Vec<String> = Vec::new();
            for c in constraints {
                if let TableConstraint::Unique {
                    is_primary,
                    columns,
                    ..
                } = c
                {
                    if *is_primary {
                        pk_columns.extend(columns.iter().map(|ident| ident.value.clone()));
                    }
                }
            }

            // 2. Parse columns
            for col in columns {
                let col_name = col.name.value.clone();
                let typ = format!("{:?}", col.data_type);

                // Check inline primary key
                let is_inline_pk = col
                    .options
                    .iter()
                    .any(|opt| matches!(opt.option, ColumnOption::Unique { is_primary: true }));

                // Check table-level primary key
                let is_table_pk = pk_columns.iter().any(|pk| pk == &col_name);

                let is_primary_key = is_inline_pk || is_table_pk;

                // Check NOT NULL
                let has_not_null = col
                    .options
                    .iter()
                    .any(|opt| matches!(opt.option, ColumnOption::NotNull));

                // Determine nullability
                let nullable = !(has_not_null || is_primary_key);

                cols.push(Column {
                    name: col_name,
                    sql_type: typ,
                    nullable,
                });
            }

            Ok(Table {
                name: table_name,
                columns: cols,
            })
        }
        _ => Err("Not a CREATE TABLE statement".into()),
    }
}

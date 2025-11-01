use crate::types::Table;
use std::fmt::Write;

fn map_sql_type_to_rust(sql_type: &str, nullable: bool) -> String {
    // simple mapping
    let base = if sql_type.starts_with("DataType::Varchar")
        || sql_type.starts_with("DataType::Char")
    {
        "String"
    } else if sql_type.starts_with("DataType::Int") {
        "i32"
    } else if sql_type.starts_with("DataType::BigInt") {
        "i64"
    } else if sql_type.starts_with("DataType::Float") || sql_type.starts_with("DataType::Double") {
        "f64"
    } else if sql_type.starts_with("DataType::Timestamp") {
        "chrono::NaiveDateTime"
    } else {
        // fallback
        "String"
    };

    if nullable {
        format!("Option<{}>", base)
    } else {
        base.to_string()
    }
}

pub fn generate_rust_struct(table: &Table) -> String {
    let mut s = String::new();
    write!(
        &mut s,
        "#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]\n"
    )
    .unwrap();
    write!(&mut s, "pub struct {} {{\n", to_camel_case(&table.name)).unwrap();
    for col in &table.columns {
        let field_name = to_snake_case(&col.name);
        let rust_type = map_sql_type_to_rust(&col.sql_type, col.nullable);
        write!(&mut s, "    pub {}: {},\n", field_name, rust_type).unwrap();
    }
    write!(&mut s, "}}\n").unwrap();
    s
}

fn map_sql_type_to_go(sql_type: &str, nullable: bool) -> String {
    // แบบง่าย ๆ
    let mut go_type =
        if sql_type.starts_with("DataType::Varchar") || sql_type.starts_with("DataType::Char") {
            "string".to_string()
        } else if sql_type.starts_with("DataType::Int") {
            "int64".to_string()
        } else if sql_type.starts_with("DataType::BigInt") {
            "int64".to_string()
        } else if sql_type.starts_with("DataType::Timestamp") {
            "time.Time".to_string()
        } else {
            "string".to_string()
        };

    if nullable {
        go_type = format!("*{}", go_type);
    }
    go_type
}

pub fn generate_go_struct(table: &Table) -> String {
    let mut s = String::new();
    s.push_str("package models\n\n");
    s.push_str("import \"time\"\n\n");
    s.push_str(&format!("type {} struct {{\n", to_camel_case(&table.name)));
    for col in &table.columns {
        let field_name = to_camel_case(&col.name);
        let go_type = map_sql_type_to_go(&col.sql_type, col.nullable);
        let tag = format!("`db:\"{}\" json:\"{}\"`", col.name, col.name);
        s.push_str(&format!("    {} {} {}\n", field_name, go_type, tag));
    }
    s.push_str("}\n");
    s
}

fn to_camel_case(s: &str) -> String {
    s.split('_')
        .map(|p| {
            let mut c = p.chars();
            match c.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect()
}

fn to_snake_case(s: &str) -> String {
    // simple pass through; you might refine
    s.to_lowercase()
}

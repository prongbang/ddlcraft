pub struct Column {
    pub name: String,
    pub sql_type: String,
    pub nullable: bool,
}

pub struct Table {
    pub name: String,
    pub columns: Vec<Column>,
}

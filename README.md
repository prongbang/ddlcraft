# ddlcraft

DDL Craft is a command-line helper that turns `CREATE TABLE` statements into language-specific struct definitions. The current focus is generating Rust or Go data models that mirror the schema of a table definition.

## Features
- Parse a single `CREATE TABLE` statement with [`sqlparser`](https://crates.io/crates/sqlparser)
- Emit Rust structs with `serde` derives or Go structs with struct tags
- Detect primary keys and `NOT NULL` constraints to toggle field nullability
- Provide a quick starting point for cross-language schema parity

## Usage
```bash
ddlcraft --file path/to/schema.sql --lang rust
```

CLI flags:
- `--file, -f` – path to a `.sql` file that holds exactly one `CREATE TABLE` statement
- `--lang, -l` – target language (`rust` or `go`, defaults to `rust`)

## Example
The repository ships with [`users.sql`](users.sql):

```sql
CREATE TABLE users (
    id SERIAL PRIMARY KEY,
    username VARCHAR(50) NOT NULL,
    email VARCHAR(100),
    created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
    data JSONB,
    user_uuid UUID
);
```

Running the generator for Rust and Go illustrates the current output:

```bash
ddlcraft --file users.sql --lang rust
```

```rust
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Users {
    pub id: String,
    pub username: String,
    pub email: Option<String>,
    pub created_at: Option<String>,
    pub data: Option<String>,
    pub user_uuid: Option<String>,
}
```

```bash
ddlcraft --file users.sql --lang go
```

```go
package models

import "time"

type Users struct {
    Id string `db:"id" json:"id"`
    Username string `db:"username" json:"username"`
    Email *string `db:"email" json:"email"`
    CreatedAt *string `db:"created_at" json:"created_at"`
    Data *string `db:"data" json:"data"`
    UserUuid *string `db:"user_uuid" json:"user_uuid"`
}
```

> **Note**
> Type inference is deliberately minimal today. Types that do not map to an explicit rule fall back to `String` (Rust) or `string` (Go). Extend the mappings in `src/generator.rs` to tighten the translation for your schemas.

## Development
- `cargo run -- --file users.sql --lang rust` – quick sanity check
- `cargo fmt` – format the source if you contribute changes

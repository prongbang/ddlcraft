run:
	echo 'CREATE TABLE users (id SERIAL PRIMARY KEY,username VARCHAR(50) NOT NULL,email VARCHAR(100),created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),data JSONB,user_uuid UUID);' > users.sql
	cargo run -- --file users.sql --lang go
	cargo run -- --file users.sql --lang rust

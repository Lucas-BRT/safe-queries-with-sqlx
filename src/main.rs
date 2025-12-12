#![allow(unused)]
use sqlx::{PgPool, types::Uuid};

const DB_URL: &str = "postgres://postgres:postgres@localhost:5432/sqlx";

#[derive(Debug)]
struct User {
    id: Uuid,
    name: String,
    age: i64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let conn = PgPool::connect(DB_URL).await?;

    let result = sqlx::query_as!(User, "SELECT * FROM users")
        .fetch_all(&conn)
        .await?;

    println!("{:#?}", result);

    Ok(())
}

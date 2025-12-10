#![allow(dead_code)]
use sqlx::PgPool;

const DB_URL: &str = "postgres://postgres:postgres@localhost:5432/sqlx";

#[derive(Debug, sqlx::FromRow)]
struct User {
    id: i64,
    name: String,
    age: i64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let conn = PgPool::connect(DB_URL).await?;

    let result = sqlx::query_as::<_, User>("SELECT * FROM users")
        .fetch_all(&conn)
        .await?;

    println!("{:#?}", result);

    Ok(())
}

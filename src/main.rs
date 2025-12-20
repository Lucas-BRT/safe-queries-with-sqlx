#![allow(unused)]
use sqlx::{
    PgPool,
    types::{BigDecimal, Uuid},
};

const DB_URL: &str = "postgres://postgres:postgres@localhost:5432/sqlx";

#[derive(Debug)]
struct User {
    id: Uuid,
    name: String,
    age: i64,
}

#[derive(Debug, sqlx::Type)]
#[sqlx(type_name = "ProductKind", rename_all = "lowercase")]
enum ProductKind {
    Digital,
    Physical,
}

#[derive(Debug)]
struct Product {
    id: Uuid,
    name: String,
    price: BigDecimal,
    description: Option<String>,
    kind: ProductKind,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let conn = PgPool::connect(DB_URL).await?;

    // let result = sqlx::query_as!(User, "SELECT * FROM users")
    //     .fetch_all(&conn)
    //     .await?;

    // println!("{:#?}", result);

    let result = sqlx::query_as!(
        Product,
        r#"
            SELECT
                id,
                name,
                price,
                description,
                kind as "kind: ProductKind"
            FROM products
        "#
    )
    .fetch_all(&conn)
    .await?;

    println!("{:#?}", result);

    Ok(())
}

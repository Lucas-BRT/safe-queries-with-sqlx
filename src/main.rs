#![allow(unused)]
use chrono::{DateTime, Utc};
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
    price: i64,
    description: Option<String>,
    kind: ProductKind,
}

#[derive(Debug)]
struct Order {
    id: Uuid,
    customer_id: Uuid,
    product_id: Uuid,
    quantity: i64,
    created_at: DateTime<Utc>,
}

#[derive(Debug)]
struct ProductCount {
    name: String,
    count: i64,
}

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let conn = PgPool::connect(DB_URL).await?;

    let user_product_count = sqlx::query_as!(
        ProductCount,
        r#"
            SELECT u.name, COUNT(o.id) AS "count!"
            FROM users u
            LEFT JOIN orders o
            ON o.customer_id = u.id
            GROUP BY u.name
        "#,
    )
    .fetch_all(&conn)
    .await?;

    println!("user_product_count: {:#?}", user_product_count);

    Ok(())
}

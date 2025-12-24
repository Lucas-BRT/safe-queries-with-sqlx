#![allow(unused)]
use sqlx::{
    PgPool,
    types::{BigDecimal, Uuid},
};
use chrono::{DateTime, Utc};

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

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
    let conn = PgPool::connect(DB_URL).await?;

    let user = sqlx::query_as!(
        User,
        r#"
            SELECT
                *
            FROM users
        "#
    )
    .fetch_one(&conn)
    .await?;

    println!("user: {:#?}", user);

    let products = sqlx::query_as!(
        Product,
        r#"
            SELECT
                p.id,
                p.name,
                p.price,
                p.description,
                p.kind as "kind: ProductKind"
            FROM products p
            JOIN orders o
            ON o.product_id = p.id
            WHERE o.customer_id = $1
        "#,
        user.id
    )
    .fetch_all(&conn)
    .await?;

    println!("{:#?}", products);

    Ok(())
}

use bit_vec::BitVec;
use sqlx::Row;
use sqlx::{Pool, Postgres};

async fn get_pool() -> Result<Pool<Postgres>, sqlx::Error> {
    dotenvy::dotenv().ok();
    let database_url =
        std::env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env file");

    let pool = Pool::<Postgres>::connect(&database_url).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(pool)
}

async fn get_varying(pool: &Pool<Postgres>) -> Result<BitVec, sqlx::Error> {
    let row = sqlx::query("SELECT bit_vec from bit_table_varying where id = 1")
        .fetch_one(pool)
        .await?;

    let bvec: BitVec = row.get("bit_vec");
    Ok(bvec)
}

async fn insert_varying(pool: &Pool<Postgres>, bit_vec: BitVec) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO bit_table_varying (bit_vec) VALUES ($1)")
        .bind(bit_vec)
        .execute(pool)
        .await?;
    Ok(())
}

async fn get_fixed(pool: &Pool<Postgres>) -> Result<BitVec, sqlx::Error> {
    let result = sqlx::query_scalar!("SELECT bit_vec from bit_table_fixed where id = 1")
        .fetch_one(pool)
        .await?;

    match result {
        Some(bvec) => Ok(bvec),
        None => Err(sqlx::Error::RowNotFound),
    }
}

async fn insert_fixed(pool: &Pool<Postgres>, bit_vec: BitVec) -> Result<(), sqlx::Error> {
    sqlx::query!("INSERT INTO bit_table_fixed (bit_vec) VALUES ($1)", bit_vec)
        .execute(pool)
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pool = get_pool().await?;

    let mut bv1 = BitVec::from_elem(8, false);
    bv1.set(0, true);
    bv1.set(2, true);
    bv1.set(7, true);

    let mut bv2 = BitVec::from_elem(64, false);
    bv2.set(0, true);
    bv2.set(2, true);
    bv2.set(63, true);

    insert_varying(&pool, bv1).await?;
    let varying = get_varying(&pool).await?;
    println!("Result varying: {:?}", varying);

    insert_fixed(&pool, bv2).await?;
    let fixed = get_fixed(&pool).await?;
    println!("Result fixed: {:?}", fixed);

    Ok(())
}

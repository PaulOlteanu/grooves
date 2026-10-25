use sqlx::FromRow;

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct Session {
    pub id: i32,
    pub user_id: i32,
    pub token_hash: Vec<u8>,
}

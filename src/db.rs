use crate::prelude::*;

pub async fn user_exist_from_email(pool: &PgPool, email: &String) -> Result<bool, ApiError> {
    let row = sqlx::query("SELECT 1 FROM Users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(|_| ApiError::InternalError)?;
    Ok(row.is_some())
}

pub async fn check_password(
    pool: &PgPool,
    email: &String,
    password: String,
) -> Result<bool, ApiError> {
    let password_db: String = sqlx::query("SELECT password_hash FROM Users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => ApiError::Unauthorized,
            _ => ApiError::InternalError,
        })?
        .get(0);

    let parsed_hash = PasswordHash::new(&password_db).map_err(|_| ApiError::Unauthorized)?;
    let is_valid = Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok();
    Ok(is_valid)
}

pub async fn register_user(
    pool: &PgPool,
    register_user_info: RegisterUserInfo,
    hash: String,
) -> Result<(), ApiError> {
    sqlx::query(
        "INSERT INTO Users (name, lastname, email, password_hash)
                            VALUES ($1, $2 ,$3 , $4)",
    )
    .bind(register_user_info.name)
    .bind(register_user_info.lastname)
    .bind(register_user_info.email)
    .bind(hash)
    .execute(pool)
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            ApiError::InvalidInput("Email already used".to_string())
        }
        _ => ApiError::InternalError,
    })?;

    Ok(())
}

pub async fn get_user_id_from_email(pool: &PgPool, email: &String) -> Result<i32, ApiError> {
    let user_id: i32 = sqlx::query("SELECT id FROM Users WHERE email = $1")
        .bind(email)
        .fetch_one(pool)
        .await
        .map_err(|_| ApiError::InternalError)?
        .get(0);

    Ok(user_id)
}
pub async fn store_cookie_to_db(
    pool: &PgPool,
    cookie: &Cookie<'_>,
    user_id: i32,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO Sessions (token_hash, user_id, expires_at) VALUES ($1 ,$2 ,$3)")
        .bind(hash_token(cookie.value()))
        .bind(user_id)
        .bind(cookie.expires_datetime())
        .execute(pool)
        .await
        .map_err(|error| {
            eprintln!("{error}");
            ApiError::InternalError
        })?;

    Ok(())
}

pub async fn verify_session_cookie(pool: &PgPool, jar: &CookieJar) -> Result<bool, ApiError> {
    let cookie_value: Option<String> = jar
        .get("session_id")
        .map(|cookie| cookie.value_trimmed().to_owned());
    let row = sqlx::query(
        "SELECT * FROM Sessions INNER JOIN Users ON Sessions.user_id = Users.id WHERE token_hash = $1",
    )
    .bind(hash_token(&cookie_value.unwrap_or("-1".to_string())))
    .fetch_optional(pool)
    .await
    .map_err(|error| match error {
        sqlx::Error::RowNotFound => ApiError::NotFound,
        _ => ApiError::InternalError
    })?;

    match row {
        None => Ok(false),
        Some(row) => {
            let expires_date: OffsetDateTime = row.get("expires_at");
            Ok(expires_date >= OffsetDateTime::now_utc())
        }
    }
}

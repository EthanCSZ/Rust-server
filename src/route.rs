use crate::prelude::*;

pub fn new_app(pool: Pool<Postgres>) -> Router {
    Router::new()
        .route("/", get(home_page))
        .route("/login", get(login_page).post(handle_login))
        .route("/register", get(register_page).post(handle_register))
        .route("/logout", post(handle_logout))
        .route("/me", get(handle_me))
        .with_state(pool)
}

async fn handle_me(State(pool): State<PgPool>, jar: CookieJar) -> Result<Json<UserInfo>, ApiError> {
    if verify_if_cookie_exist(&jar, "session_id") {
        let cookie_value = jar
            .get("session_id")
            .map(|cookie| cookie.value_trimmed().to_owned());

        let user_info: UserInfo = sqlx::query_as(
            "SELECT name, lastname, email FROM Sessions INNER JOIN Users ON Sessions.user_id = Users.id WHERE token_hash = $1",
        )
        .bind(hash_token(&cookie_value.unwrap_or("-1".to_string())))
        .fetch_one(&pool)
        .await
        .map_err(|_| ApiError::NotFound)?;

        Ok(Json(user_info))
    } else {
        Err(ApiError::Unauthorized)
    }
}

async fn handle_logout(
    State(pool): State<PgPool>,
    mut jar: CookieJar,
) -> Result<impl IntoResponse, ApiError> {
    if verify_if_cookie_exist(&jar, "session_id") {
        let cookie_value = jar
            .get("session_id")
            .map(|cookie| cookie.value_trimmed().to_owned());

        sqlx::query("DELETE FROM Sessions WHERE token_hash = $1")
            .bind(hash_token(&cookie_value.unwrap_or("-1".to_string())))
            .execute(&pool)
            .await
            .map_err(|_| ApiError::InternalError)?;

        jar = jar.remove("session_id");
    }

    Ok((jar, Redirect::to("/login").into_response()))
}

async fn login_page() -> Html<&'static str> {
    Html(include_str!("../static/login.html"))
}

async fn register_page() -> Html<&'static str> {
    Html(include_str!("../static/register.html"))
}
async fn home_page(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<impl IntoResponse, ApiError> {
    if verify_session_cookie(&pool, &jar).await? {
        Ok(Html(include_str!("../static/home.html")).into_response())
    } else {
        Ok(Redirect::to("/login").into_response())
    }
}
async fn handle_login(
    State(pool): State<PgPool>,
    mut jar: CookieJar,
    Json(login_user_info): Json<LoginUserInfo>,
) -> Result<impl IntoResponse, ApiError> {
    if verify_session_cookie(&pool, &jar).await? {
        return Ok((jar, Redirect::to("/")));
    }

    if user_exist_from_email(&pool, &login_user_info.email).await?
        && check_password(&pool, &login_user_info.email, login_user_info.password).await?
    {
        let user_id: i32 = get_user_id_from_email(&pool, &login_user_info.email).await?;
        let token = generate_token();
        let cookie = Cookie::build(("session_id", token))
            .expires(OffsetDateTime::now_utc() + Duration::hours(1))
            .secure(true)
            .http_only(true)
            .same_site(SameSite::Strict)
            .path("/")
            .build();
        store_cookie_to_db(&pool, &cookie, user_id).await?;
        jar = jar.add(cookie);

        Ok((jar, Redirect::to("/")))
    } else {
        Err(ApiError::Unauthorized)
    }
}

async fn handle_register(
    State(pool): State<PgPool>,
    Json(register_login_info): Json<RegisterUserInfo>,
) -> Result<StatusCode, ApiError> {
    if user_exist_from_email(&pool, &register_login_info.email).await? {
        Err(ApiError::InternalError)
    } else {
        let hash = hash_passwd(&register_login_info.password)?;
        register_user(&pool, register_login_info, hash).await?;

        Ok(StatusCode::CREATED)
    }
}

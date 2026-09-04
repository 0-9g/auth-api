use actix_web::{web, HttpResponse};
use bcrypt::{hash, verify, DEFAULT_COST};
use chrono::Utc;
use jsonwebtoken::{encode, EncodingKey, Header};
use sqlx::PgPool;
use crate::{
    config::Config,
    errors::AppError,
    middleware::AuthUser,
    models::{AuthResponse, Claims, LoginRequest, RegisterRequest, User, UserResponse},
};

pub async fn register(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<RegisterRequest>,
) -> Result<HttpResponse, AppError> {
    if body.email.is_empty() || body.username.is_empty() || body.password.is_empty() {
        return Err(AppError::BadRequest(
            "Email, username, and password are required".into(),
        ));
    }

    if body.password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters".into(),
        ));
    }

    let password_hash = hash(&body.password, DEFAULT_COST)?;

    let user = sqlx::query_as::<_, User>(
        "INSERT INTO users (email, username, password_hash) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(&body.email)
    .bind(&body.username)
    .bind(&password_hash)
    .fetch_one(pool.get_ref())
    .await?;

    let token = create_token(&user, &config)?;

    Ok(HttpResponse::Created().json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}

pub async fn login(
    pool: web::Data<PgPool>,
    config: web::Data<Config>,
    body: web::Json<LoginRequest>,
) -> Result<HttpResponse, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1",
    )
    .bind(&body.email)
    .fetch_optional(pool.get_ref())
    .await?
    .ok_or(AppError::Unauthorized)?;

    let valid = verify(&body.password, &user.password_hash)?;

    if !valid {
        return Err(AppError::Unauthorized);
    }

    let token = create_token(&user, &config)?;

    Ok(HttpResponse::Ok().json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}

pub async fn me(
    auth_user: AuthUser,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, AppError> {
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE id = $1",
    )
    .bind(auth_user.user_id)
    .fetch_one(pool.get_ref())
    .await?;

    Ok(HttpResponse::Ok().json(UserResponse::from(user)))
}

fn create_token(user: &User, config: &Config) -> Result<String, AppError> {
    let now = Utc::now();
    let exp = now + chrono::Duration::hours(config.jwt_expiration_hours as i64);

    let claims = Claims {
        sub: user.id,
        email: user.email.clone(),
        exp: exp.timestamp() as usize,
        iat: now.timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(config.jwt_secret.as_bytes()),
    )?;

    Ok(token)
}

use actix_web::{dev::Payload, web, FromRequest, HttpRequest};
use std::future::{ready, Ready};
use jsonwebtoken::{decode, DecodingKey, Validation, Algorithm};
use uuid::Uuid;

use crate::{config::Config, errors::AppError, models::Claims};

pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
}

impl FromRequest for AuthUser {
    type Error = AppError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let token = req
            .headers()
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));

        let token = match token {
            Some(t) => t,
            None => return ready(Err(AppError::Unauthorized)),
        };

        let config = req.app_data::<web::Data<Config>>().cloned();

        let config = match config {
            Some(c) => c,
            None => return ready(Err(AppError::Internal)),
        };

        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(config.jwt_secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        );

        match token_data {
            Ok(data) => ready(Ok(AuthUser {
                user_id: data.claims.sub,
                email: data.claims.email,
            })),
            Err(_) => ready(Err(AppError::Unauthorized)),
        }
    }
}

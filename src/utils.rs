use crate::prelude::*;

pub fn generate_token() -> String {
    let mut token = [0u8; 32];
    rand::rng().fill_bytes(&mut token);
    hex::encode(token)
}

pub fn hash_passwd(password: &String) -> Result<String, ApiError> {
    let hashed_password = Argon2::default()
        .hash_password(password.as_bytes())
        .map_err(|_| ApiError::InternalError)?
        .to_string();

    Ok(hashed_password)
}

pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub fn verify_if_cookie_exist(jar: &CookieJar, cookie_name: &str) -> bool {
    let cookie_value = jar.get(cookie_name);
    cookie_value.is_some()
}

pub fn load_config() -> Result<Config, Box<dyn std::error::Error>> {
    let data = std::fs::read_to_string("./config/config.toml")?;
    let config: Config = toml::from_str(&data)?;

    Ok(config)
}

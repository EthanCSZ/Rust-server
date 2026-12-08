# Rust Server

A basic web server written in **Rust** with [axum](https://github.com/tokio-rs/axum). It handles registration, login and cookie-based sessions stored in a **PostgreSQL** database.

## Features

- Registration with an **Argon2**-hashed password and a unique email
- Login that creates a session based on a random 256-bit token
- Logout deletes the entry in the database and removes the cookie
- Sessions are valid for **1 hour**
- Protected pages (e.g. `home.html`) that require a valid session
- Automatic cleanup of expired sessions through a PostgreSQL trigger
- HTTPS using `rustls`
- Server configuration handled in a TOML config file

## Database

### `Users` table

| Column | Type | Constraints |
|---|---|---|
| `id` | `serial` | Primary key |
| `name` | `varchar(50)` | `NOT NULL` |
| `lastname` | `varchar(50)` | `NOT NULL` |
| `email` | `varchar(100)` | `NOT NULL`, `UNIQUE` |
| `password_hash` | `varchar(255)` | `NOT NULL` |

### `Sessions` table

| Column | Type | Constraints |
|---|---|---|
| `token_hash` | `varchar(255)` | Primary key |
| `user_id` | `INT` | `NOT NULL`, foreign key referencing `Users(id)` |
| `expires_at` | `TIMESTAMPTZ` | `NOT NULL` |

### Auto delete

- Deleting a user deletes their sessions
- After every `INSERT` in the `Sessions` table, a trigger deletes all expired sessions

## Routes

| Method | Path | Description |
|---|---|---|
| `GET` | `/login` | Gives `login.html` |
| `POST` | `/login` | Sends email and password to the server. If correct, creates a session and redirects to `/home` |
| `GET` | `/register` | Gives `register.html` |
| `POST` | `/register` | Sends name, lastname, email and password to the server and creates a new user |
| `GET` | `/home` | Sends `home.html` if the session is valid, otherwise redirects to `/login` |
| `GET` | `/me` | Returns name, lastname and email of the logged-in user as JSON |
| `POST` | `/logout` | Deletes the session and the cookie of the logged-in user and redirects to `/login` |

## Getting started

### Requirements

- [Rust](https://rustup.rs/) (edition 2024, so a recent version)
- [Docker](https://www.docker.com/) (or an existing PostgreSQL instance)
- `openssl` to generate a development certificate

### Database setup

If you are using the Dockerfile, the `rustDB` database will be created for you, but you can use your own database (note that if you do, you'll need to update the database URL in the config file).

You can either run the SQL files or copy the queries inside and execute them in your database.

### Certificate

The certificate and key obviously don't come with this GitHub repo. You have to use your own certificate. For development and testing, you can use a self-signed certificate generated with OpenSSL:

```bash
openssl req -x509 -newkey rsa:4096 -nodes -days 365 \
  -keyout config/key.pem -out config/cert.pem
```

> **Note:** the server does not support encrypted keys.

### Configure

Edit `config/config.toml` as needed:

```toml
[server_config]
ip = "127.0.0.1" # IP the server listens on
port = 8080      # Port the server listens on

[db_config]
url = "postgres://user:secret@localhost:5432/rustDB" # Database URL the server uses to connect to PostgreSQL
max_connections = 10                                 # Maximum number of connections the server can use (pool)

[cert_config]
cert_path = "config/cert.pem"  # Path to the certificate
key_path = "config/key.pem"    # Path to the key
```

This file is read from `./config/config.toml`.

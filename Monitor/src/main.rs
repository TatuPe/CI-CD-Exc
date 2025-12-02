//! Run with
//!
//! ```not_rust
//! cd examples && cargo run -p example-sqlite
//! ```

use std::path::Path;
use std::process::Command;
use axum::response::{Html, IntoResponse, Redirect};
use axum::routing::post;
use axum::{routing::get, Router};
use axum::{Extension, Form};
use axum_login::{
    axum_sessions::{async_session::MemoryStore, SessionLayer},
    secrecy::SecretVec,
    AuthLayer, AuthUser, RequireAuthorizationLayer, SqliteStore,
};

use rand::Rng;
use serde::Deserialize;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::{Pool, Sqlite};

use tower_http::services::{ServeDir, ServeFile};

#[tokio::main]
async fn main() {
    let secret = rand::thread_rng().gen::<[u8; 64]>();

    let session_store = MemoryStore::new();
    let session_layer = SessionLayer::new(session_store, &secret).with_secure(false);

    let pool = SqlitePoolOptions::new()
        .connect("sqlite/users.db")
        .await
        .unwrap();

    let user_store = SqliteStore::<User>::new(pool.clone());
    let auth_layer = AuthLayer::new(user_store, &secret);

    let state = AppState { pool };

    let default_path_service =
        ServeDir::new("assets").not_found_service(ServeFile::new("assets/NotFound.html"));
    let app = Router::new()
        .route("/protected", get(protected_handler))
        .route_layer(RequireAuthorizationLayer::<i64, User>::login())
        .route("/switch", get(switch_handler))
        .route_layer(RequireAuthorizationLayer::<i64, User>::login())
        .route("/discard", get(discard_handler))
        .route_layer(RequireAuthorizationLayer::<i64, User>::login())
        .route("/log", get(log_handler))
        .route_layer(RequireAuthorizationLayer::<i64, User>::login())
        .route("/clear", get(clear_handler))
        .route_layer(RequireAuthorizationLayer::<i64, User>::login())
        .route("/login", post(login_handler))
        .route("/logout", get(logout_handler))
        .nest_service("/", default_path_service)
        .layer(auth_layer)
        .layer(session_layer)
        .layer(Extension(state));

    let addr = "0.0.0.0:3000".parse().unwrap();
    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn login_handler(
    mut auth: AuthContext,
    Extension(state): Extension<AppState>,
    Form(login): Form<Login>,
) -> impl IntoResponse {
    let user: User = match sqlx::query_as("select * from users where email = ? and password_hash=?")
        .bind(&login.email)
        .bind(&login.password)
        .fetch_one(&state.pool)
        .await {
            Ok(u) => u,
            Err(_) => User { id: -1, password_hash: "".to_string(), email: "".to_string() },
        };

    let redirect = match auth.login(&user).await {
        Ok(_) => {
            println!("Copy current config");
            let _ = Command::new("cp").arg("/opt/nginx/sites-available/current").arg("/opt/nginx/sites-enabled/").spawn();   
            println!("Reload nginx");
            let _ = Command::new("docker").arg("exec").arg("nginx").arg("nginx").arg("-s").arg("reload").spawn();
            Redirect::to("/protected")},
        Err(_) => Redirect::to("/"),
    };

    return  redirect;
}

async fn logout_handler(mut auth: AuthContext) -> impl IntoResponse {
    match &auth.current_user {
        Some(current_user) => {
            println!("Logging out user: {:?}", current_user);
            let _ = Command::new("rm").arg("/opt/nginx/sites-enabled/current").spawn();
            println!("Reload nginx");
            let _ = Command::new("docker").arg("exec").arg("nginx").arg("nginx").arg("-s").arg("reload").spawn();
            auth.logout().await;
        }
        None => {
            println!("user not logged in");
        }
    }

    Redirect::to("/")
}

async fn protected_handler(Extension(user): Extension<User>) -> impl IntoResponse {
    let _ = format!("Logged in as: {}", user.email);
    let output = format!(
        "<h1>Hello, {}</h1><br />
        <button onclick=\"location.href='/switch'\" type=\"button\">Switch</button><br />
        <button onclick=\"location.href='/discard'\" type=\"button\">Discard</button><br />
        <button onclick=\"location.href='/log'\" type=\"button\">Log</button><br />
        <button onclick=\"location.href='/clear'\" type=\"button\">Clear log</button><br />
        <button onclick=\"location.href='/logout'\" type=\"button\">logout</button>",
        user.email
    );
    Html(output)
}

// TODO: Maybe error handling
async fn switch_handler() -> impl IntoResponse {
    println!("Switch server");
    if Path::is_file(Path::new("/opt/nginx/sites-available/server-a")) {
        println!("From b to a");
        let _ = Command::new("mv").arg("/opt/nginx/sites-available/current").arg("/opt/nginx/sites-available/server-b").spawn();
        let _ = Command::new("mv").arg("/opt/nginx/sites-available/server-a").arg("/opt/nginx/sites-available/current").spawn();
        let _ = Command::new("rm").arg("/opt/nginx/sites-enabled/current").spawn();
        let _ = Command::new("cp").arg("/opt/nginx/sites-available/current").arg("/opt/nginx/sites-enabled/current").spawn();
        
    }
    else if Path::is_file(Path::new("/opt/nginx/sites-available/server-b")) {
        println!("From a to b");
        let _ = Command::new("mv").arg("/opt/nginx/sites-available/current").arg("/opt/nginx/sites-available/server-a").spawn();
        let _ = Command::new("mv").arg("/opt/nginx/sites-available/server-b").arg("/opt/nginx/sites-available/current").spawn();
        let _ = Command::new("rm").arg("/opt/nginx/sites-enabled/current").spawn();
        let _ = Command::new("cp").arg("/opt/nginx/sites-available/current").arg("/opt/nginx/sites-enabled/current").spawn();
    }

    println!("Reload nginx");
    let _ = Command::new("docker").arg("exec").arg("nginx").arg("nginx").arg("-s").arg("reload").spawn();

    let output = format!(
        "<p>Switch completed</p><br />
        <button onclick=\"location.href='/protected'\" type=\"button\">Back to management page</button>"
    );
    Html(output)
}

// TODO:
async fn discard_handler() -> impl IntoResponse {

    let _ = Command::new("docker").arg("compose").arg("-f").arg("/opt/server-1-0/docker-compose.yml").arg("down").spawn();
    
    let output = format!(
        "<p>Discard completed</p><br />
        <button onclick=\"location.href='/protected'\" type=\"button\">Back to management page</button>"
    );
    Html(output)
}

// TODO:
async fn log_handler() -> impl IntoResponse {
    
    let output = format!(
        "<p>Switch completed</p><br />
        <button onclick=\"location.href='/protected'\" type=\"button\">Back to management page</button>"
    );
    Html(output)
}

// TODO: done
async fn clear_handler() -> impl IntoResponse {
    
    let _ = Command::new("rm").arg("/opt/data/log.txt").spawn();
    let _ = Command::new("touch").arg("/opt/data/log.txt").spawn();

    let output = format!(
        "<p>Clear completed</p><br />
        <button onclick=\"location.href='/protected'\" type=\"button\">Back to management page</button>"
    );
    Html(output)
}

#[derive(Clone, Debug)]
struct AppState {
    pool: Pool<Sqlite>,
}

#[derive(Deserialize, Debug)]
struct Login {
    email: String,
    password: String,
}

#[derive(Debug, Default, Clone, sqlx::FromRow)]
struct User {
    id: i64,
    password_hash: String,
    email: String,
}

impl AuthUser<i64> for User {
    fn get_id(&self) -> i64 {
        self.id
    }

    fn get_password_hash(&self) -> SecretVec<u8> {
        SecretVec::new(self.password_hash.clone().into())
    }
}

type AuthContext = axum_login::extractors::AuthContext<i64, User, SqliteStore<User>>;

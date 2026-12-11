use actix_files as fs;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use askama::Template;
use dotenv::dotenv;
use serde::Deserialize;
use std::env;

// Версионирование статики (cache busting), значение задаётся в build.rs
static BUILD_VERSION: &str = env!("BUILD_VERSION");

#[derive(Template)]
#[template(path = "login.html")]
pub struct LoginTemplate {
    pub error: Option<String>,
    pub static_version: &'static str,
}

#[derive(Deserialize)]
pub struct LoginData {
    pub username: String,
    pub password: String,
}

// Страница авторизации
#[get("/")]
async fn show_login_form() -> impl Responder {
    let template = LoginTemplate {
        error: None,
        static_version: BUILD_VERSION,
    };
    HttpResponse::Ok()
        .content_type("text/html; charset=utf-8")
        .body(template.render().unwrap_or_else(|_| "Error rendering template".to_string()))
}

// Заглушка: БД ещё нет, поэтому вход пока всегда отклоняется
#[post("/login")]
async fn login(_form: web::Form<LoginData>) -> impl Responder {
    HttpResponse::Unauthorized().json(serde_json::json!({
        "error": "База данных ещё не подключена"
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    let bind_ip = env::var("BIND_IP").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    println!("Сервер запущен: http://{}", bind_ip);

    HttpServer::new(|| {
        App::new()
            .service(show_login_form)
            .service(login)
            .service(fs::Files::new("/css", "src/css"))
            .service(fs::Files::new("/js", "src/js"))
            .service(fs::Files::new("/static", "src/static"))
    })
    .workers(2)
    .bind(bind_ip)?
    .run()
    .await
}
use std::{ collections::HashMap, sync::{ Arc, RwLock } };

use axum::{
    Json,
    Router,
    extract::{ Path, State },
    http::StatusCode,
    response::{ IntoResponse, Redirect, Response },
    routing::{ get, post },
};
use rand::{ Rng, distr::Alphanumeric };
use serde::{ Deserialize, Serialize };

type Db = Arc<RwLock<HashMap<String, String>>>;

#[derive(Deserialize)]
struct CreateRequest {
    url: String,
}

#[derive(Serialize)]
struct CreateResponse {
    short_url: String,
}

async fn shorten_url(
    State(db): State<Db>,
    Json(payload): Json<CreateRequest>
) -> impl IntoResponse {
    let id: String = rand::rng()
        .sample_iter(&Alphanumeric)
        .take(6)
        .map(char::from)
        .collect();

    {
        let mut db_guard = db.write().unwrap();

        db_guard.insert(id.clone(), payload.url);
    }

    let response = CreateResponse {
        short_url: format!("http://localhost:3000/{}", id),
    };

    (StatusCode::CREATED, Json(response))
}

async fn redirect_url(Path(id): Path<String>, State(db): State<Db>) -> Response {
    let target_url;

    {
        let db_guard = db.read().unwrap();

        if let Some(url) = db_guard.get(&id) {
            target_url = Some(url.clone());
        } else {
            target_url = None;
        }
    }

    match target_url {
        Some(url) => { Redirect::to(&url).into_response() }
        None => { (StatusCode::NOT_FOUND, "Url tidak ditemukan").into_response() }
    }
}

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(RwLock::new(HashMap::new()));

    let app = Router::new()
        .route("/", post(shorten_url))
        .route("/{id}", get(redirect_url))
        .with_state(db);

    println!("Server berjalan di http://localhost:3000");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

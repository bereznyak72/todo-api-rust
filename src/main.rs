use serde::{Serialize, Deserialize};
use std::sync::{Arc, Mutex};
use axum::{Router, routing::{get, post, put, delete}};
mod handlers;


#[derive(Debug, Clone, Serialize, Deserialize)]
struct Todo {
    id: u32,
    title: String,
    completed: bool
}


#[derive(Clone)]
struct AppState {
    todos: Arc<Mutex<Vec<Todo>>>,
    next_id: Arc<Mutex<u32>>
}


#[tokio::main]
async fn main() {
    let state = AppState {
        todos: Arc::new(Mutex::new(Vec::new())),
        next_id: Arc::new(Mutex::new(1))
    };

    let app = Router::new()
        .route("/todos", get(handlers::get_todos))
        .route("/todos", post(handlers::create_todo))
        .route("/todos/:id", get(handlers::get_todo_by_id))
        .route("/todos/:id", put(handlers::update_todo))
        .route("/todos/:id", delete(handlers::delete_todo))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

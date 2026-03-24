use axum::{Json, extract::{State, Path}};
use serde::Deserialize;
use crate::{Todo, AppState};


#[derive(Deserialize)]
pub struct CreateTodoRequest {
    pub title: String,
}


#[derive(Deserialize)]
pub struct UpdateTodoRequest {
    pub title: Option<String>,
    pub completed: Option<bool>,
}


pub async fn get_todos(
    State(state): State<AppState>,
) -> Json<Vec<Todo>> {
    let todos = state.todos.lock().unwrap();
    Json(todos.clone())
}


pub async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<CreateTodoRequest>,
) -> Json<Todo> {
    let mut next_id = state.next_id.lock().unwrap();
    let id: u32 = *next_id;
    *next_id += 1;

    let todo: Todo = Todo { 
        id,
        title: payload.title,
        completed: false
    };

    let mut todos = state.todos.lock().unwrap();
    todos.push(todo.clone());
    
    Json(todo)
}


pub async fn get_todo_by_id(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<Json<Todo>, String> {
    let todos = state.todos.lock().unwrap();

    match todos.iter().find(|todo| todo.id == id) {
        Some(todo) => Ok(Json(todo.clone())),
        None => Err(format!("Task with id {} not found", id)),
    }
}


pub async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<u32>,
    Json(payload): Json<UpdateTodoRequest>,
) -> Result<Json<Todo>, String> {
    let mut todos = state.todos.lock().unwrap();

    match todos.iter_mut().find(|todo| todo.id == id) {
        Some(todo) => {
            if let Some(title) = payload.title {
                todo.title = title;
            }
            if let Some(completed) =  payload.completed {
                todo.completed = completed
            }
            Ok(Json(todo.clone()))
        }
        None => Err(format!("Task with id {} not found", id)),
    }
}


pub async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<u32>,
) -> Result<String, String> {
    let mut todos = state.todos.lock().unwrap();

    let position = todos.iter().position(|todo| todo.id == id);

    match position {
        Some(index) => {
            todos.remove(index);
            Ok(format!("Task with id {} deleted", id))
        }
        None => Err(format!("Task with id {} not found", id)),
    }
}

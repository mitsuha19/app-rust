
use laravel::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
struct Project {
    id: u64,
    name: &'static str,
    description: &'static str,
}

#[derive(Serialize)]
pub struct ProjectResponse {
    data: Vec<Project>,
}

pub async fn index() -> Json<ProjectResponse> {
    Json(ProjectResponse {
        data: vec![
            Project {
                id: 1,
                name: "Learn Rust",
                description: "Learn Rust with Laravel Rust",
            },
            Project {
                id: 2,
                name: "Build API",
                description: "Build a Task Management API",
            },
        ],
    })
}

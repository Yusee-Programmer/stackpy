// stackpy-core/src/server.rs
use axum::{
    response::{Html, IntoResponse},
    routing::get,
    Json, Router,
};
use serde_json::Value;
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tera::Tera;
use tower_http::services::ServeDir;
use tracing::info;

/// Minimal modular server for StackPy core.
/// - Allows registering JSON routes (static JSON stored as strings)
/// - Allows enabling template directory (Tera)
/// - Allows serving a frontend directory (ServeDir)
#[derive(Clone)]
pub struct StackPyServer {
    /// map path -> JSON string
    json_routes: Arc<Mutex<HashMap<String, String>>>,
    /// template directory, if any
    template_dir: Option<String>,
    /// frontend directory to serve, if any
    frontend_dir: Option<String>,
}

impl StackPyServer {
    /// Create a new server instance.
    pub fn new() -> Self {
        Self {
            json_routes: Arc::new(Mutex::new(HashMap::new())),
            template_dir: None,
            frontend_dir: None,
        }
    }

    /// Add a JSON route where `json_body` is a JSON string.
    /// Example:
    /// server.add_json_route("/api/ping", r#"{"pong": true}"#.to_string());
    pub fn add_json_route(&self, path: &str, json_body: String) {
        let mut routes = self.json_routes.lock().unwrap();
        routes.insert(path.to_string(), json_body);
    }

    /// Set templates directory for Tera (e.g. "templates")
    pub fn enable_templates(&mut self, template_dir: &str) {
        self.template_dir = Some(template_dir.to_string());
    }

    /// Register a template route (path -> template filename). You must call enable_templates first.
    pub fn add_template_route(&self, _path: &str, _template_file: &str) {
        // This server-level API reserves the ability to register
        // template routes in the future. For now template rendering
        // is demonstrated via default "/" or configurable logic in run().
        // The method is a placeholder for future per-path template handlers.
    }

    /// Set frontend build directory (e.g. "frontend/dist")
    pub fn serve_frontend(&mut self, frontend_dir: &str) {
        self.frontend_dir = Some(frontend_dir.to_string());
    }

    /// Build router from current configuration and serve on the given address.
    ///
    /// This function is async and should be `.await`-ed or run inside a Tokio runtime.
    pub async fn run(&self, addr: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // set up tracing/logs
        tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
            .init();

        let mut app = Router::new();

        // Attach JSON routes
        let json_map = self.json_routes.lock().unwrap().clone();
        for (path, json_string) in json_map.into_iter() {
            // clone the string into handler
            let body = json_string.clone();
            let handler = move || {
                // parse JSON string into serde_json::Value
                let v: Value = match serde_json::from_str(&body) {
                    Ok(val) => val,
                    Err(_) => Value::String(body.clone()),
                };
                Json(v)
            };

            // axum wants an async handler - wrap into async closure
            let route_handler = move || {
                let handler = handler.clone();
                async move { (handler)() }
            };

            app = app.route(&path, get(route_handler));
        }

        // Template support (serve a simple index if templates dir provided)
        if let Some(ref tpl_dir) = self.template_dir {
            // Attempt to initialize Tera
            match Tera::new(&format!("{}/**/*", tpl_dir.trim_end_matches('/'))) {
                Ok(tera) => {
                    // simple route "/" renders index.html if present
                    let t = Arc::new(tera);
                    app = app.route(
                        "/",
                        get(move || {
                            let t = t.clone();
                            async move {
                                match t.render("index.html", &tera::Context::new()) {
                                    Ok(s) => Html(s).into_response(),
                                    Err(e) => {
                                        let msg = format!("Template error: {}", e);
                                        (axum::http::StatusCode::INTERNAL_SERVER_ERROR, msg)
                                            .into_response()
                                    }
                                }
                            }
                        }),
                    );
                }
                Err(e) => {
                    eprintln!("tera init error: {}", e);
                }
            }
        }

        // If frontend directory provided, mount ServeDir as fallback (so API takes precedence)
        if let Some(ref frontend) = self.frontend_dir {
            let sd = ServeDir::new(frontend.clone());
            app = app.fallback_service(axum::routing::get_service(sd).handle_error(
                |err: std::io::Error| async move {
                    (
                        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                        format!("Static file serving error: {}", err),
                    )
                },
            ));
        }

        let socket: SocketAddr = addr.parse()?;
        info!("🚀 StackPy core running at http://{}", socket);

        axum::Server::bind(&socket)
            .serve(app.into_make_service())
            .await?;

        Ok(())
    }
}

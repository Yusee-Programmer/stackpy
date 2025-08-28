use pyo3::prelude::*;
use serde_json::json;
use std::collections::HashMap;
use stackpy_core::StackPyApp;

#[pyclass]
pub struct App {
    inner: StackPyApp,
}

#[pymethods]
impl App {
    #[new]
    fn new() -> Self {
        Self {
            inner: StackPyApp::new(),
        }
    }

    fn route(&mut self, path: &str, py: Python, callback: PyObject) {
        let cb = callback.clone();
        self.inner.add_json_route(path, move || {
            let result = cb.call0(py).unwrap();
            result.extract(py).unwrap()
        });
    }

    fn enable_templates(&mut self, path: &str) {
        self.inner.enable_templates(path);
    }

    fn render_template(&self, file: &str, ctx: HashMap<String, String>) -> String {
        let html = self.inner.render_template(file, ctx);
        html.into_response().into_body().to_string()
    }

    fn serve_frontend(&mut self, path: &str) {
        self.inner.serve_frontend(path);
    }

    fn run(&self, addr: &str) {
        pyo3_asyncio::tokio::get_runtime().block_on(self.inner.clone().run(addr));
    }
}

use std::collections::HashMap;

use crate::http::{Request, Response};

/// A synchronous function that handles an HTTP request and returns a response.
pub type Handler = fn(&Request) -> Response;

/// Stores and manages application routes.
///
/// Routes are registered using an HTTP method and a path,
/// with each route associated with a request handler.

#[derive(Debug)]
pub struct Router {
    routes: HashMap<(String, String), Handler>,
}

impl Router {
    /// Creates a new, empty router.
    pub fn new() -> Self {
        Self {
            routes: HashMap::new(),
        }
    }
    /// Registers a route for the specified HTTP method.
    fn add_route(&mut self, method: &str, path: &str, handler: Handler) {
	    self.routes.insert(
	        (method.to_string(), path.to_string()),
	        handler,
	    );
	}
	/// Registers a POST route.
	pub fn post(&mut self, path: &str, handler: Handler) {
	    self.add_route("POST", path, handler);
	}

	/// Registers a PUT route.
	pub fn put(&mut self, path: &str, handler: Handler) {
	    self.add_route("PUT", path, handler);
	}
	/// Registers a PATCH route.
	pub fn patch(&mut self, path: &str, handler: Handler) {
	    self.add_route("PATCH", path, handler);
	}
	/// Registers a DELETE route.
	pub fn delete(&mut self, path: &str, handler: Handler) {
	    self.add_route("DELETE", path, handler);
	}
    /// Registers a GET route with its corresponding request handler.
	pub fn get(&mut self, path: &str, handler: Handler) {
	    self.add_route("GET", path, handler);
	}
	/// Executes the handler associated with the incoming request.
	///
	/// Returns a 404 response if no matching route is registered.
	pub fn handle(&self, request: &Request) -> Response {
	    let key = (
	        request.method.clone(),
	        request.target.clone(),
	    );

	    match self.routes.get(&key) {
	        Some(handler) => handler(request),
	        None => {
	            let mut response = Response::new(404, "Not Found");
	            response.set_body("Route not found");
	            response
	        }
	    }
	}

}
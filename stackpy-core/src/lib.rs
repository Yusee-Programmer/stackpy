// stackpy-core/src/lib.rs
//! Re-export the main server type and modules for StackPy core.

pub mod server;
pub mod router;
pub mod request;
pub mod response;

pub use server::StackPyServer;

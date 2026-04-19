pub mod cli;
pub mod cloud;
pub mod config;
pub mod error;
pub mod local;
pub mod router;

pub use cli::{CliCommand, ParsedArgs, parse_args};
pub use cloud::{CloudProvider, get_cloud_provider};
pub use config::AppConfig;
pub use error::AppError;
pub use local::{LocalClient, LocalRequest, StubLocalClient};
pub use router::{IntendedTarget, build_router_prompt, determine_intent, parse_router_output};

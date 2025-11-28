
use thiserror::Error;

pub type Result<T> = std::result::Result<T, SimulationError>;

// Define our error types. These may be customized for our error handling cases.
// Now we will be able to write our own errors, defer to an underlying error
// implementation, or do something in between.
#[derive(Error, Debug)]
pub enum SimulationError {
    #[error("Invalid Message")]
    InvalidMessage,
    #[error("Invalid Simulation Configuration")]
    InvalidConfiguration,
    #[error("Model Not Found")]
    ModelNotFound,
}



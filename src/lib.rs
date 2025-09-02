#![forbid(unsafe_code)]

pub mod choice;
pub mod config;
pub mod error;
pub mod opt;
pub mod parse;
pub mod parse_error;
pub mod reader;
pub mod result;
pub mod writeable;
pub mod writer; // Add this module declaration

// Re-export main types for easier testing
pub use choice::{Choice, ChoiceKind};
pub use config::{Config, StreamingConfig};
pub use error::Error;
pub use opt::Opt;
pub use reader::{BufReader, ProgressReporter, SimpleProgressReporter};
pub use result::Result;
pub use writer::WriteReceiver;

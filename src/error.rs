use wasm_bindgen::JsValue;

/// The result type used by this library.
pub type Result<T> = std::result::Result<T, Error>;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Error {
    NotFound(String),
    BrowserError(String),
    Attribute(String),
    Other(String),
}

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self::Other(message.into())
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Error::NotFound(msg.into())
    }
}

impl From<()> for Error {
    fn from(_: ()) -> Self {
        Error::NotFound("Not found".into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound(message)
            | Self::Attribute(message)
            | Self::BrowserError(message)
            | Self::Other(message) => {
                write!(f, "{}", message)
            }
        }
    }
}

impl std::error::Error for Error {}

/// Converts a `None` into an `Error`, logging it to the browser console.
pub trait OptionErrExt<T> {
    fn err(self) -> Result<T>;
}

impl<T> OptionErrExt<T> for Option<T> {
    #[track_caller]
    fn err(self) -> Result<T> {
        self.ok_or_else(|| {
            let location = std::panic::Location::caller();
            let error = Error::NotFound(format!("value not found at {location}"));
            gloo::console::error!(error.to_string());
            error
        })
    }
}

pub fn browser_error_message(value: JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}

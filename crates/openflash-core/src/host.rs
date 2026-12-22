//! Embedded host application abstraction.

use std::path::PathBuf;

use crate::{Error, Result};

/// A value crossing the boundary between ActionScript and the host
/// application.
///
/// Only simple types cross the boundary directly; objects and arrays are
/// converted to host representations by the API layer. The distinction
/// between [`ExternalValue::Undefined`] and [`ExternalValue::Null`] is
/// preserved because ActionScript distinguishes them.
#[derive(Debug, Clone, PartialEq)]
pub enum ExternalValue {
    /// No value.
    Undefined,
    /// Explicit null.
    Null,
    /// Boolean.
    Bool(bool),
    /// Numeric value (ActionScript numbers are IEEE-754 doubles).
    Number(f64),
    /// String.
    String(String),
}

impl ExternalValue {
    /// Whether this value is `Undefined` or `Null`.
    pub const fn is_nullish(&self) -> bool {
        matches!(self, Self::Undefined | Self::Null)
    }
}

impl From<bool> for ExternalValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for ExternalValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<String> for ExternalValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for ExternalValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_string())
    }
}

/// Services provided by the application hosting the OpenFlash runtime.
///
/// The CLI binary and, later, the Windows ActiveX layer implement this
/// trait. Every method has a conservative default so a host only implements
/// what it can actually do; unsupported capabilities fail with
/// [`Error::Unsupported`] instead of pretending to work.
///
/// # Contract
///
/// - Methods are called from the runtime thread; the trait requires neither
///   [`Send`] nor [`Sync`].
/// - Implementations must not panic. Failures are returned as [`Error`]
///   values and surfaced to content by the API layer.
/// - `ExternalInterface` calls may be re-entrant in Flash, so a host must
///   not synchronously call back into the runtime from
///   [`HostApplication::call_external`] unless the runtime documents
///   re-entrancy for that path.
/// - [`HostApplication::storage_directory`] returns a directory the runtime
///   may create and write to, or `None` to disable persistence.
/// - Default implementations return [`Error::Unsupported`] for capabilities
///   the host does not provide; [`HostApplication::set_title`] is a no-op
///   and [`HostApplication::storage_directory`] returns `None`.
///
/// # Examples
///
/// A host only implements what it supports:
///
/// ```
/// use openflash_core::HostApplication;
///
/// struct MinimalHost;
/// impl HostApplication for MinimalHost {}
///
/// let mut host = MinimalHost;
/// assert!(host.fscommand("quit", "").is_err());
/// assert!(host.storage_directory().is_none());
/// ```
pub trait HostApplication {
    /// Handle an `fscommand` call from content.
    fn fscommand(&mut self, command: &str, args: &str) -> Result<()> {
        let _ = (command, args);
        Err(Error::Unsupported("fscommand".to_string()))
    }

    /// Invoke a host function on behalf of `ExternalInterface.call`.
    fn call_external(&mut self, function: &str, args: &[ExternalValue]) -> Result<ExternalValue> {
        let _ = (function, args);
        Err(Error::Unsupported("ExternalInterface".to_string()))
    }

    /// Open a URL requested by content.
    fn navigate_to_url(&mut self, url: &str, target: &str) -> Result<()> {
        let _ = (url, target);
        Err(Error::Unsupported("navigateToURL".to_string()))
    }

    /// Change the title of the host window.
    fn set_title(&mut self, title: &str) {
        let _ = title;
    }

    /// Enter or leave full-screen mode.
    fn set_fullscreen(&mut self, fullscreen: bool) -> Result<()> {
        let _ = fullscreen;
        Err(Error::Unsupported("fullscreen".to_string()))
    }

    /// Directory the runtime may use for persistent storage.
    ///
    /// `None` disables persistent storage in this host.
    fn storage_directory(&self) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{ExternalValue, HostApplication};
    use crate::Error;

    struct MinimalHost;

    impl HostApplication for MinimalHost {}

    #[test]
    fn host_defaults_are_conservative() {
        let mut host = MinimalHost;
        assert!(matches!(
            host.fscommand("quit", ""),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            host.call_external("alert", &[ExternalValue::from("hi")]),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            host.navigate_to_url("https://example.com", "_blank"),
            Err(Error::Unsupported(_))
        ));
        assert!(matches!(
            host.set_fullscreen(true),
            Err(Error::Unsupported(_))
        ));
        assert!(host.storage_directory().is_none());
        host.set_title("OpenFlash");
    }

    #[test]
    fn host_is_object_safe() {
        let host: &dyn HostApplication = &MinimalHost;
        assert!(host.storage_directory().is_none());
    }

    #[test]
    fn external_values_convert() {
        assert_eq!(ExternalValue::from(true), ExternalValue::Bool(true));
        assert_eq!(ExternalValue::from(1.5), ExternalValue::Number(1.5));
        assert_eq!(
            ExternalValue::from("text"),
            ExternalValue::String("text".to_string())
        );
        assert!(ExternalValue::Undefined.is_nullish());
        assert!(ExternalValue::Null.is_nullish());
        assert!(!ExternalValue::from(0.0).is_nullish());
    }
}

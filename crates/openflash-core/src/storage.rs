//! Persistent storage abstraction.

use crate::Result;

/// Persistent key-value storage for local shared objects and runtime data.
///
/// Names are opaque, path-safe identifiers chosen by the runtime (for
/// example a sandbox prefix plus an object name). Implementations must not
/// treat them as arbitrary filesystem paths or allow them to escape their
/// storage directory.
///
/// # Contract
///
/// - Names are non-empty UTF-8 strings without path separators, `.`/`..`
///   components or platform-reserved characters. The runtime generates safe
///   names, and implementations still validate them (defense in depth),
///   returning [`crate::Error::InvalidData`] for unsafe input.
/// - Values are arbitrary bytes, including empty ones.
/// - [`Storage::write`] is durable and atomic before it returns: a crash or
///   concurrent reader never observes a partially written value.
/// - [`Storage::read`] returns `None` for unknown names;
///   [`Storage::remove`] treats unknown names as a no-op.
/// - [`Storage::list`] returns every stored name; ordering is unspecified.
/// - Corrupt entries are reported as errors, never as panics.
/// - `read` and `list` take `&self`, so a [`Sync`] implementation may serve
///   concurrent readers, while writes require exclusive access by type.
pub trait Storage {
    /// Read the value stored under `name`, if any.
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>>;

    /// Store `data` under `name`, replacing any previous value.
    ///
    /// The write must be durable before this returns.
    fn write(&mut self, name: &str, data: &[u8]) -> Result<()>;

    /// Remove the value stored under `name`.
    ///
    /// Removing a name that does not exist is not an error.
    fn remove(&mut self, name: &str) -> Result<()>;

    /// List all stored names.
    fn list(&self) -> Result<Vec<String>>;
}

#[cfg(test)]
mod tests {
    use super::Storage;
    use crate::Result;
    use std::collections::HashMap;

    #[derive(Default)]
    struct MemoryStorage {
        entries: HashMap<String, Vec<u8>>,
    }

    impl Storage for MemoryStorage {
        fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
            Ok(self.entries.get(name).cloned())
        }

        fn write(&mut self, name: &str, data: &[u8]) -> Result<()> {
            self.entries.insert(name.to_string(), data.to_vec());
            Ok(())
        }

        fn remove(&mut self, name: &str) -> Result<()> {
            self.entries.remove(name);
            Ok(())
        }

        fn list(&self) -> Result<Vec<String>> {
            let mut names: Vec<String> = self.entries.keys().cloned().collect();
            names.sort();
            Ok(names)
        }
    }

    #[test]
    fn storage_round_trip() {
        let mut storage = MemoryStorage::default();
        assert_eq!(storage.read("missing").unwrap(), None);

        storage.write("save", b"data").unwrap();
        assert_eq!(storage.read("save").unwrap(), Some(b"data".to_vec()));
        assert_eq!(storage.list().unwrap(), vec!["save".to_string()]);

        storage.remove("save").unwrap();
        storage.remove("save").unwrap();
        assert!(storage.list().unwrap().is_empty());
    }

    #[test]
    fn storage_is_object_safe() {
        let storage: &dyn Storage = &MemoryStorage::default();
        assert!(storage.list().unwrap().is_empty());
    }
}

//! Provides [NamedFile], which encapsulates [File] and its name.
use std::fs::File;
use std::ops::{Deref, DerefMut};
use std::path::Path;

/// Encapsulates [File] with `T` as its name.
///
/// The encapsulated name can be accessed with [AsRef].
pub struct NamedFile<T> {
    file: File,
    name: T,
}

impl<T> NamedFile<T> {
    /// Create a new [NamedFile].
    #[inline]
    pub fn new(file: File, name: T) -> Self {
        Self { file, name }
    }
}

impl<T> Deref for NamedFile<T> {
    type Target = File;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.file
    }
}

impl<T> DerefMut for NamedFile<T> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.file
    }
}

impl<T> AsRef<Path> for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    fn as_ref(&self) -> &Path {
        self.name.as_ref()
    }
}

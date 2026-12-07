//! Provides [NamedFile], which encapsulates [File] and its name.
//!
//! The [NamedFile] is comparable using its name and can be a key in any collections.
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::path::Path;

/// Encapsulates [File] with `T` as its name.
pub struct NamedFile<T> {
    file: File,
    name: T,
}

impl<T> NamedFile<T>
where
    T: AsRef<Path>,
{
    /// Create a new [NamedFile].
    #[inline]
    pub fn new(file: File, name: T) -> Self {
        Self { file, name }
    }

    /// Returns `name` that was passed to [Self::new()].
    #[inline]
    pub fn name(&self) -> &Path {
        self.name.as_ref()
    }
}

impl<T> Borrow<Path> for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    fn borrow(&self) -> &Path {
        self.name.as_ref()
    }
}

impl<T> PartialEq for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.name.as_ref() == other.name.as_ref()
    }
}

impl<T> Eq for NamedFile<T> where T: AsRef<Path> {}

impl<T> PartialOrd for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    #[allow(clippy::non_canonical_partial_ord_impl)] // We want to forward implementation.
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.name.as_ref().partial_cmp(other.name.as_ref())
    }
}

impl<T> Ord for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.name.as_ref().cmp(other.name.as_ref())
    }
}

impl<T> Hash for NamedFile<T>
where
    T: AsRef<Path>,
{
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.name.as_ref().hash(state);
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

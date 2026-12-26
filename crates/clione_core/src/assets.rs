use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

/// A keyed collection of shared assets, usually stored as a resource.
///
/// ```
/// use clione_core::Assets;
///
/// let mut assets = Assets::new();
/// assets.insert("greeting", String::from("hello"));
///
/// let handle = assets.get(&"greeting").unwrap();
/// assert_eq!(handle.asset.as_str(), "hello");
/// ```
pub struct Assets<K: Hash + Eq, T> {
    /// The shared assets by key.
    pub assets: HashMap<K, Arc<T>>,
}

/// A shared reference to an asset.
///
/// Cloning is cheap. The asset stays alive as long as a handle exists, even
/// after it was removed from or replaced in its [`Assets`] collection.
#[derive(Debug, Default)]
pub struct Handle<T> {
    /// The shared asset.
    pub asset: Arc<T>,
}

impl<T> Clone for Handle<T> {
    fn clone(&self) -> Self {
        Self {
            asset: Arc::clone(&self.asset),
        }
    }
}

impl<K, T> Assets<K, T>
where
    K: Hash + Eq,
{
    /// Creates an empty collection.
    pub fn new() -> Self {
        Self {
            assets: HashMap::new(),
        }
    }

    /// Inserts an asset, replacing any asset with the same key.
    ///
    /// Existing handles keep referring to the replaced asset.
    pub fn insert(&mut self, key: K, asset: T) {
        self.assets.insert(key, Arc::new(asset));
    }

    /// Returns a handle to the asset with the given key.
    pub fn get(&self, key: &K) -> Option<Handle<T>> {
        self.assets.get(key).map(|asset| Handle {
            asset: Arc::clone(asset),
        })
    }

    /// Removes the asset with the given key and returns a handle to it.
    pub fn remove(&mut self, key: &K) -> Option<Handle<T>> {
        self.assets.remove(key).map(|asset| Handle {
            asset: Arc::clone(&asset),
        })
    }
}

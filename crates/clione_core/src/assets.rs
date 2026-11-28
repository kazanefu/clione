use std::collections::HashMap;
use std::hash::Hash;
use std::sync::Arc;

/// A collection of assets that can be shared across systems and resources.
pub struct Assets<K: Hash + Eq, T> {
    /// The underlying storage for the assets, using a `HashMap` to associate keys with shared references to the assets.
    pub assets: HashMap<K, Arc<T>>,
}

/// A handle to an asset that can be shared across systems and resources.
#[derive(Debug, Default)]
pub struct Handle<T> {
    /// The shared reference to the asset, wrapped in an `Arc` for thread-safe reference counting.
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
    /// Creates a new `Assets` collection.
    pub fn new() -> Self {
        Self {
            assets: HashMap::new(),
        }
    }

    /// Inserts an asset into the collection, associating it with the given key.
    pub fn insert(&mut self, key: K, asset: T) {
        self.assets.insert(key, Arc::new(asset));
    }

    /// Retrieves a handle to the asset associated with the given key, if it exists.
    pub fn get(&self, key: &K) -> Option<Handle<T>> {
        self.assets.get(key).map(|asset| Handle {
            asset: Arc::clone(asset),
        })
    }

    /// Removes the asset associated with the given key from the collection, returning a handle to it if it existed.
    pub fn remove(&mut self, key: &K) -> Option<Handle<T>> {
        self.assets.remove(key).map(|asset| Handle {
            asset: Arc::clone(&asset),
        })
    }
}

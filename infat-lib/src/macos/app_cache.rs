//! Application discovery cache for performance optimization

use std::collections::HashMap;
use std::path::PathBuf;

/// Cache for application discovery operations
///
/// This cache is designed to be used within a single command execution
/// to avoid repeated filesystem scans when resolving multiple applications.
#[derive(Debug, Default)]
pub struct AppCache {
    /// Map of all discovered apps: app_name (lowercase) -> app_path
    apps_by_name: HashMap<String, PathBuf>,

    /// Map of bundle_id -> app_path (from Info.plist reads)
    apps_by_bundle_id: HashMap<String, PathBuf>,

    /// Map of app_path -> bundle_id (cached Info.plist reads)
    bundle_ids_by_path: HashMap<PathBuf, String>,

    /// Map of app_path -> app_name (display name from Info.plist)
    app_names_by_path: HashMap<PathBuf, String>,

    /// Flag indicating whether we've scanned for all apps
    has_scanned_all_apps: bool,
}

impl AppCache {
    /// Create a new empty cache
    pub fn new() -> Self {
        Self::default()
    }

    /// Get an app path by name (case-insensitive)
    pub fn get_by_name(&self, name: &str) -> Option<&PathBuf> {
        self.apps_by_name.get(&name.to_lowercase())
    }

    /// Get an app path by bundle ID
    pub fn get_by_bundle_id(&self, bundle_id: &str) -> Option<&PathBuf> {
        self.apps_by_bundle_id.get(bundle_id)
    }

    /// Get cached bundle ID for a path
    pub fn get_bundle_id(&self, path: &PathBuf) -> Option<&String> {
        self.bundle_ids_by_path.get(path)
    }

    /// Get cached app name for a path
    pub fn get_app_name(&self, path: &PathBuf) -> Option<&String> {
        self.app_names_by_path.get(path)
    }

    /// Store an app by name
    pub fn insert_by_name(&mut self, name: String, path: PathBuf) {
        self.apps_by_name.insert(name.to_lowercase(), path);
    }

    /// Store an app by bundle ID
    pub fn insert_by_bundle_id(&mut self, bundle_id: String, path: PathBuf) {
        self.apps_by_bundle_id.insert(bundle_id, path);
    }

    /// Store a bundle ID for a path
    pub fn insert_bundle_id(&mut self, path: PathBuf, bundle_id: String) {
        self.bundle_ids_by_path.insert(path, bundle_id);
    }

    /// Store an app name for a path
    pub fn insert_app_name(&mut self, path: PathBuf, app_name: String) {
        self.app_names_by_path.insert(path, app_name);
    }

    /// Mark that we've completed a full filesystem scan
    pub fn mark_scanned(&mut self) {
        self.has_scanned_all_apps = true;
    }

    /// Check if we've already scanned for all apps
    pub fn has_scanned(&self) -> bool {
        self.has_scanned_all_apps
    }

    /// Get statistics about the cache
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            apps_by_name: self.apps_by_name.len(),
            apps_by_bundle_id: self.apps_by_bundle_id.len(),
            bundle_ids_cached: self.bundle_ids_by_path.len(),
            app_names_cached: self.app_names_by_path.len(),
        }
    }
}

/// Statistics about cache contents
#[derive(Debug, Clone)]
pub struct CacheStats {
    pub apps_by_name: usize,
    pub apps_by_bundle_id: usize,
    pub bundle_ids_cached: usize,
    pub app_names_cached: usize,
}

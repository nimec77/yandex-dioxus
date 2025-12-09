use core::fmt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sort {
    Alphabetic,
    Relevance,
    Downloads,
    RecentDownloads,
    RecentUpdates,
    NewlyAdded,
}

impl Sort {
    pub fn to_api_str(&self) -> &str {
        match self {
            Sort::Alphabetic => "alphabetic",
            Sort::Relevance => "relevance",
            Sort::Downloads => "downloads",
            Sort::RecentDownloads => "recent_downloads",
            Sort::RecentUpdates => "recent_updates",
            Sort::NewlyAdded => "newly_added",
        }
    }
}

impl fmt::Display for Sort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Sort::Alphabetic => write!(f, "Alphabetic"),
            Sort::Relevance => write!(f, "Relevance"),
            Sort::Downloads => write!(f, "Downloads"),
            Sort::RecentDownloads => write!(f, "RecentDownloads"),
            Sort::RecentUpdates => write!(f, "RecentUpdates"),
            Sort::NewlyAdded => write!(f, "NewlyAdded"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Crate {
    id: String,
    name: String,
    description: Option<String>,
    documentation: Option<String>,
    repository: Option<String>,
    homepage: Option<String>,
    license: Option<String>,
    downloads: Option<u64>,
    updated: Option<String>,
    created: Option<String>,
    versions: Vec<Option<u64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CratesPage {
    pub crates: Vec<Crate>
}

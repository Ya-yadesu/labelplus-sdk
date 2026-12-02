use std::sync::{Arc, RwLock};

pub const DEFAULT_CATEGORIES: [&str; 2] = ["框内", "框外"];

pub const DEFAULT_LP_VERSION: (u32, u32) = (1, 0);

#[derive(Clone, Debug, PartialEq)]
pub struct LabelData {
    pub x: f64,
    pub y: f64,
    pub category_index: u32,
    pub translation: String,
    pub proofread_text: String,
    pub proofread_confirmed: bool,
}

impl LabelData {
    pub fn new(x: f64, y: f64, category_index: u32, translation: impl Into<String>) -> Self {
        Self {
            x,
            y,
            category_index,
            translation: translation.into(),
            proofread_text: String::new(),
            proofread_confirmed: false,
        }
    }

    #[inline]
    pub fn effective_text(&self) -> &str {
        if self.proofread_confirmed {
            &self.proofread_text
        } else {
            &self.translation
        }
    }
}

#[derive(Debug)]
pub struct PageData {
    pub name: String,
    pub labels: Vec<Arc<RwLock<LabelData>>>,
}

impl PageData {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            labels: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct ProjectData {
    pub lp_version: (u32, u32),
    pub categories: Vec<String>,
    pub comment: String,
    pub pages: Vec<Arc<RwLock<PageData>>>,
}

impl Default for ProjectData {
    fn default() -> Self {
        Self::new()
    }
}

impl ProjectData {
    pub fn new() -> Self {
        Self {
            lp_version: DEFAULT_LP_VERSION,
            categories: DEFAULT_CATEGORIES.iter().map(|s| (*s).to_string()).collect(),
            comment: String::new(),
            pages: Vec::new(),
        }
    }

    pub fn normalize_category_name(name: &str) -> String {
        name.replace("\r\n", " ")
            .replace(['\r', '\n', '\t'], " ")
            .trim()
            .to_string()
    }
}

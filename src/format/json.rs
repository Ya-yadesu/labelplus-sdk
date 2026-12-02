use std::sync::{Arc, RwLock};

use serde::{Deserialize, Serialize};

use crate::format::LpFormatError;
use crate::model::{DEFAULT_LP_VERSION, LabelData, PageData, ProjectData};

pub const SDK_JSON_SCHEMA_VERSION: u32 = 1;

fn default_schema_version() -> u32 {
    SDK_JSON_SCHEMA_VERSION
}

fn default_lp_version() -> (u32, u32) {
    DEFAULT_LP_VERSION
}

#[derive(Serialize, Deserialize)]
struct JsonProject {
    #[serde(default = "default_schema_version")]
    schema_version: u32,
    #[serde(default = "default_lp_version")]
    lp_version: (u32, u32),
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    comment: String,
    #[serde(default)]
    pages: Vec<JsonPage>,
}

#[derive(Serialize, Deserialize)]
struct JsonPage {
    name: String,
    #[serde(default)]
    labels: Vec<JsonLabel>,
}

#[derive(Serialize, Deserialize)]
struct JsonLabel {
    x: f64,
    y: f64,
    category_index: u32,
    #[serde(default)]
    translation: String,
    #[serde(default)]
    proofread_text: String,
    #[serde(default)]
    proofread_confirmed: bool,
}

pub fn to_json_string(project: &ProjectData) -> Result<String, LpFormatError> {
    let mut pages = Vec::with_capacity(project.pages.len());
    for page_lock in &project.pages {
        let page = page_lock.read().unwrap_or_else(|e| e.into_inner());
        let mut labels = Vec::with_capacity(page.labels.len());
        for label_lock in &page.labels {
            let label = label_lock.read().unwrap_or_else(|e| e.into_inner());
            labels.push(JsonLabel {
                x: label.x,
                y: label.y,
                category_index: label.category_index,
                translation: label.translation.clone(),
                proofread_text: label.proofread_text.clone(),
                proofread_confirmed: label.proofread_confirmed,
            });
        }
        pages.push(JsonPage {
            name: page.name.clone(),
            labels,
        });
    }

    let doc = JsonProject {
        schema_version: SDK_JSON_SCHEMA_VERSION,
        lp_version: project.lp_version,
        categories: project.categories.clone(),
        comment: project.comment.clone(),
        pages,
    };

    Ok(serde_json::to_string_pretty(&doc)?)
}

pub fn from_json_str(input: &str) -> Result<ProjectData, LpFormatError> {
    let stripped = input.strip_prefix('\u{FEFF}').unwrap_or(input);
    let doc: JsonProject = serde_json::from_str(stripped)?;

    if doc.schema_version != SDK_JSON_SCHEMA_VERSION {
        return Err(LpFormatError::UnsupportedSchemaVersion(doc.schema_version));
    }

    let mut pages = Vec::with_capacity(doc.pages.len());
    for jp in doc.pages {
        let mut page = PageData::new(jp.name);
        page.labels.reserve(jp.labels.len());
        for jl in jp.labels {
            page.labels.push(Arc::new(RwLock::new(LabelData {
                x: jl.x,
                y: jl.y,
                category_index: jl.category_index,
                translation: jl.translation,
                proofread_text: jl.proofread_text,
                proofread_confirmed: jl.proofread_confirmed,
            })));
        }
        pages.push(Arc::new(RwLock::new(page)));
    }

    Ok(ProjectData {
        lp_version: doc.lp_version,
        categories: doc.categories,
        comment: doc.comment,
        pages,
    })
}

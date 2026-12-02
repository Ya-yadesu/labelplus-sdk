use std::fmt::Write as _;
use std::sync::{Arc, RwLock};

use crate::format::LpFormatError;
use crate::model::{LabelData, PageData, ProjectData};

const PAGE_PREFIX: &str = ">>>>>>>>[";
const PAGE_SUFFIX: &str = "]<<<<<<<<";
const LABEL_PREFIX: &str = "----------------[";
const LABEL_MIDDLE: &str = "]----------------[";

fn parse_page_header(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    trimmed
        .strip_prefix(PAGE_PREFIX)
        .and_then(|rest| rest.strip_suffix(PAGE_SUFFIX))
}

fn parse_label_header(line: &str) -> Option<(f64, f64, u32)> {
    let trimmed = line.trim();
    let rest = trimmed.strip_prefix(LABEL_PREFIX)?;
    let (num_str, meta_rest) = rest.split_once(LABEL_MIDDLE)?;
    let meta_str = meta_rest.strip_suffix(']')?;

    num_str.trim().parse::<u32>().ok()?;

    let mut parts = meta_str.split(',');
    let x = parts.next()?.trim().parse::<f64>().ok()?;
    let y = parts.next()?.trim().parse::<f64>().ok()?;
    let category_index = match parts.next() {
        Some(g_str) => g_str.trim().parse::<u32>().ok()?.saturating_sub(1),
        None => 0,
    };

    if !x.is_finite() || !y.is_finite() {
        return None;
    }

    Some((x, y, category_index))
}

fn finish_text_block(lines: &mut Vec<&str>) -> String {
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let result = lines.join("\n");
    lines.clear();
    result
}

pub fn parse_lp_text(input: &str) -> Result<ProjectData, LpFormatError> {
    let stripped = input.strip_prefix('\u{FEFF}').unwrap_or(input);
    let normalized = stripped.replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = normalized.split('\n').collect();

    if lines.is_empty() {
        return Err(LpFormatError::InvalidHeader("empty input".into()));
    }

    let version_line = lines[0].trim();
    let (major_s, minor_s) = version_line.split_once(',').ok_or_else(|| {
        LpFormatError::InvalidHeader(format!("expected 'major,minor', got '{version_line}'"))
    })?;
    let major = major_s.trim().parse::<u32>().map_err(|_| {
        LpFormatError::InvalidHeader(format!("invalid major version '{major_s}'"))
    })?;
    let minor = minor_s.trim().parse::<u32>().map_err(|_| {
        LpFormatError::InvalidHeader(format!("invalid minor version '{minor_s}'"))
    })?;

    let mut idx = 1;
    if lines.get(idx).map(|s| s.trim()) != Some("-") {
        return Err(LpFormatError::InvalidHeader(
            "expected '-' separator after version line".into(),
        ));
    }
    idx += 1;

    let mut categories = Vec::new();
    let mut found_closing_sep = false;
    while idx < lines.len() {
        let trimmed = lines[idx].trim();
        idx += 1;
        if trimmed == "-" {
            found_closing_sep = true;
            break;
        }
        if !trimmed.is_empty() {
            categories.push(trimmed.to_string());
        }
    }
    if !found_closing_sep {
        return Err(LpFormatError::InvalidHeader(
            "missing closing '-' separator for categories".into(),
        ));
    }

    let mut comment_lines: Vec<&str> = Vec::new();
    while idx < lines.len() {
        if parse_page_header(lines[idx]).is_some() {
            break;
        }
        comment_lines.push(lines[idx]);
        idx += 1;
    }
    let comment = finish_text_block(&mut comment_lines);

    let mut pages: Vec<Arc<RwLock<PageData>>> = Vec::new();
    let mut current_page: Option<PageData> = None;
    let mut current_label: Option<(f64, f64, u32)> = None;
    let mut text_lines: Vec<&str> = Vec::new();

    let flush_label = |page: &mut Option<PageData>,
                       label_meta: &mut Option<(f64, f64, u32)>,
                       buf: &mut Vec<&str>| {
        if let (Some(p), Some((x, y, cat))) = (page.as_mut(), label_meta.take()) {
            let text = finish_text_block(buf);
            p.labels
                .push(Arc::new(RwLock::new(LabelData::new(x, y, cat, text))));
        } else {
            buf.clear();
        }
    };

    while idx < lines.len() {
        let line = lines[idx];
        idx += 1;

        if let Some(page_name) = parse_page_header(line) {
            flush_label(&mut current_page, &mut current_label, &mut text_lines);
            if let Some(p) = current_page.take() {
                pages.push(Arc::new(RwLock::new(p)));
            }
            current_page = Some(PageData::new(page_name));
            continue;
        }

        if let Some(meta) = parse_label_header(line) {
            if current_page.is_none() {
                return Err(LpFormatError::InvalidBody(
                    "encountered label before any page header".into(),
                ));
            }
            flush_label(&mut current_page, &mut current_label, &mut text_lines);
            current_label = Some(meta);
            continue;
        }

        if current_label.is_some() {
            text_lines.push(line);
        }
    }

    flush_label(&mut current_page, &mut current_label, &mut text_lines);
    if let Some(p) = current_page.take() {
        pages.push(Arc::new(RwLock::new(p)));
    }

    Ok(ProjectData {
        lp_version: (major, minor),
        categories,
        comment,
        pages,
    })
}

pub fn export_lp_text(project: &ProjectData) -> String {
    let mut out = String::new();

    let _ = writeln!(out, "{},{}", project.lp_version.0, project.lp_version.1);
    out.push_str("-\n");
    for cat in &project.categories {
        out.push_str(cat);
        out.push('\n');
    }
    out.push_str("-\n");

    let comment_norm = project.comment.replace("\r\n", "\n").replace('\r', "\n");
    let comment_trimmed = comment_norm.trim_end_matches('\n');
    if !comment_trimmed.is_empty() {
        out.push_str(comment_trimmed);
        out.push('\n');
    }
    out.push_str("\n\n");

    for page_lock in &project.pages {
        let page = page_lock.read().unwrap_or_else(|e| e.into_inner());
        let _ = writeln!(out, "{PAGE_PREFIX}{}{PAGE_SUFFIX}", page.name);

        for (idx, label_lock) in page.labels.iter().enumerate() {
            let label = label_lock.read().unwrap_or_else(|e| e.into_inner());
            let number = idx + 1;
            let group_1_based = label.category_index.saturating_add(1);
            let _ = writeln!(
                out,
                "{LABEL_PREFIX}{number}{LABEL_MIDDLE}{:.4},{:.4},{group_1_based}]",
                label.x, label.y
            );

            let effective = label.effective_text();
            if !effective.is_empty() {
                let text_norm = effective.replace("\r\n", "\n").replace('\r', "\n");
                let text_trimmed = text_norm.trim_end_matches('\n');
                if !text_trimmed.is_empty() {
                    out.push_str(text_trimmed);
                    out.push('\n');
                }
            }
            out.push('\n');
        }

        out.push('\n');
    }

    out
}

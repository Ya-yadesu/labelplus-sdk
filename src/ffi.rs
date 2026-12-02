use std::fs;
use std::path::Path;

use windows_core::HRESULT;

use crate::com::LpProject;
use crate::error::{E_INVALIDARG, LP_E_FORMAT, LP_E_IO, write_out};
use crate::format::{json, lp_text};
use crate::interfaces::ILpProject;
use crate::model::ProjectData;
use crate::string::{ILpString, LpStrSlice, LpString};

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_string_create(
    slice: LpStrSlice,
    out_string: *mut Option<ILpString>,
) -> HRESULT {
    let s = match unsafe { slice.as_str() } {
        Ok(s) => s,
        Err(hr) => return hr,
    };
    unsafe { write_out(out_string, LpString::new(s)) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_project_create(out_project: *mut Option<ILpProject>) -> HRESULT {
    unsafe { write_out(out_project, LpProject::from_data(ProjectData::new())) }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_project_import_lp_text(
    text: LpStrSlice,
    out_project: *mut Option<ILpProject>,
) -> HRESULT {
    let input = match unsafe { text.as_str() } {
        Ok(s) => s,
        Err(hr) => return hr,
    };
    match lp_text::parse_lp_text(input) {
        Ok(data) => unsafe { write_out(out_project, LpProject::from_data(data)) },
        Err(_) => LP_E_FORMAT,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_project_import_lp_file(
    path: LpStrSlice,
    out_project: *mut Option<ILpProject>,
) -> HRESULT {
    let path_str = match unsafe { path.as_str() } {
        Ok(s) if !s.is_empty() => s,
        Ok(_) => return E_INVALIDARG,
        Err(hr) => return hr,
    };
    let content = match fs::read_to_string(Path::new(path_str)) {
        Ok(c) => c,
        Err(_) => return LP_E_IO,
    };
    match lp_text::parse_lp_text(&content) {
        Ok(data) => unsafe { write_out(out_project, LpProject::from_data(data)) },
        Err(_) => LP_E_FORMAT,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_project_load_json(
    json_text: LpStrSlice,
    out_project: *mut Option<ILpProject>,
) -> HRESULT {
    let input = match unsafe { json_text.as_str() } {
        Ok(s) => s,
        Err(hr) => return hr,
    };
    match json::from_json_str(input) {
        Ok(data) => unsafe { write_out(out_project, LpProject::from_data(data)) },
        Err(_) => LP_E_FORMAT,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn lp_project_load_json_file(
    path: LpStrSlice,
    out_project: *mut Option<ILpProject>,
) -> HRESULT {
    let path_str = match unsafe { path.as_str() } {
        Ok(s) if !s.is_empty() => s,
        Ok(_) => return E_INVALIDARG,
        Err(hr) => return hr,
    };
    let content = match fs::read_to_string(Path::new(path_str)) {
        Ok(c) => c,
        Err(_) => return LP_E_IO,
    };
    match json::from_json_str(&content) {
        Ok(data) => unsafe { write_out(out_project, LpProject::from_data(data)) },
        Err(_) => LP_E_FORMAT,
    }
}

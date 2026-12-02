use labelplus_sdk::{
    E_BOUNDS, E_INVALIDARG, E_NOT_FOUND, E_POINTER, ILpLabel, ILpPage, ILpProject, ILpString,
    LP_E_FORMAT, LpStrSlice, S_OK, create_project, import_lp_file, import_lp_text, load_json,
    load_json_file, lp_project_create, lp_project_import_lp_text, lp_project_load_json,
    lp_string_create,
};

fn get_string(f: impl FnOnce(*mut Option<ILpString>) -> windows_core::HRESULT) -> String {
    let mut out: Option<ILpString> = None;
    let hr = f(&mut out);
    assert_eq!(hr, S_OK);
    out.expect("expected non-null ILpString").to_rust_string()
}

#[test]
fn utf8_string_wrapper_roundtrip_and_errors() {
    let sample = "你好世界 — こんにちは 42 🐧";
    let mut out: Option<ILpString> = None;
    let hr = unsafe { lp_string_create(LpStrSlice::from_str(sample), &mut out) };
    assert_eq!(hr, S_OK);

    let s = out.unwrap();
    assert_eq!(unsafe { s.byte_len() }, sample.len());
    assert_eq!(s.to_rust_string(), sample);

    let mut empty_out: Option<ILpString> = None;
    assert_eq!(
        unsafe { lp_string_create(LpStrSlice::empty(), &mut empty_out) },
        S_OK
    );
    assert_eq!(empty_out.unwrap().to_rust_string(), "");

    let mut dummy: Option<ILpString> = None;
    assert_eq!(
        unsafe {
            lp_string_create(
                LpStrSlice {
                    ptr: std::ptr::null(),
                    len: 4,
                },
                &mut dummy,
            )
        },
        E_POINTER
    );

    let invalid_utf8 = [0xFFu8, 0xFEu8];
    assert_eq!(
        unsafe {
            lp_string_create(
                LpStrSlice {
                    ptr: invalid_utf8.as_ptr(),
                    len: invalid_utf8.len(),
                },
                &mut dummy,
            )
        },
        E_INVALIDARG
    );
}

#[test]
fn project_categories_pages_and_labels_crud() {
    let project = create_project();

    assert_eq!(unsafe { project.category_count() }, 2);
    assert_eq!(
        get_string(|out| unsafe { project.get_category(0, out) }),
        "框内"
    );
    assert_eq!(
        get_string(|out| unsafe { project.get_category(1, out) }),
        "框外"
    );

    let mut new_idx = 0u32;
    assert_eq!(
        unsafe { project.add_category(LpStrSlice::from_str("  拟声词\n "), &mut new_idx) },
        S_OK
    );
    assert_eq!(new_idx, 2);
    assert_eq!(
        get_string(|out| unsafe { project.get_category(2, out) }),
        "拟声词"
    );
    assert_eq!(
        unsafe { project.rename_category(2, LpStrSlice::from_str("音效")) },
        S_OK
    );
    assert_eq!(
        get_string(|out| unsafe { project.get_category(2, out) }),
        "音效"
    );

    let mut page1: Option<ILpPage> = None;
    assert_eq!(
        unsafe { project.add_page(LpStrSlice::from_str("02.jpg"), &mut page1) },
        S_OK
    );
    let page1 = page1.unwrap();

    let mut page0: Option<ILpPage> = None;
    assert_eq!(
        unsafe { project.insert_page(0, LpStrSlice::from_str("01.jpg"), &mut page0) },
        S_OK
    );
    let page0 = page0.unwrap();

    assert_eq!(unsafe { project.page_count() }, 2);
    assert_eq!(
        get_string(|out| unsafe { page0.get_name(out) }),
        "01.jpg"
    );
    assert_eq!(
        get_string(|out| unsafe { page1.get_name(out) }),
        "02.jpg"
    );

    let mut found: Option<ILpPage> = None;
    assert_eq!(
        unsafe { project.find_page_by_name(LpStrSlice::from_str("02.JPG"), &mut found) },
        S_OK
    );
    assert_eq!(
        get_string(|out| unsafe { found.unwrap().get_name(out) }),
        "02.jpg"
    );

    let mut missing: Option<ILpPage> = None;
    assert_eq!(
        unsafe { project.find_page_by_name(LpStrSlice::from_str("99.jpg"), &mut missing) },
        E_NOT_FOUND
    );

    let mut lbl0: Option<ILpLabel> = None;
    assert_eq!(
        unsafe { page1.add_label(0.25, 0.5, 2, LpStrSlice::from_str("喀拉"), &mut lbl0) },
        S_OK
    );
    let lbl0 = lbl0.unwrap();

    assert_eq!(unsafe { project.remove_category(1) }, S_OK);
    assert_eq!(unsafe { project.category_count() }, 2);
    assert_eq!(unsafe { lbl0.get_category_index() }, 1);

    assert_eq!(unsafe { lbl0.set_position(0.75, 0.125) }, S_OK);
    assert!((unsafe { lbl0.get_x() } - 0.75).abs() < 1e-9);
    assert!((unsafe { lbl0.get_y() } - 0.125).abs() < 1e-9);
    assert_eq!(unsafe { lbl0.set_position(f64::NAN, 0.5) }, E_INVALIDARG);

    assert_eq!(unsafe { project.move_page(0, 1) }, S_OK);
    let mut first_page: Option<ILpPage> = None;
    assert_eq!(unsafe { project.get_page(0, &mut first_page) }, S_OK);
    assert_eq!(
        get_string(|out| unsafe { first_page.unwrap().get_name(out) }),
        "02.jpg"
    );
    assert_eq!(unsafe { project.remove_page(1) }, S_OK);
    assert_eq!(unsafe { project.page_count() }, 1);
    assert_eq!(unsafe { project.remove_page(1) }, E_BOUNDS);
}

#[test]
fn proofreading_export_override_and_json_persistence() {
    let project = create_project();
    assert_eq!(
        unsafe { project.set_comment(LpStrSlice::from_str("测试备注")) },
        S_OK
    );

    let mut page: Option<ILpPage> = None;
    assert_eq!(
        unsafe { project.add_page(LpStrSlice::from_str("01.jpg"), &mut page) },
        S_OK
    );
    let page = page.unwrap();

    let mut lbl1: Option<ILpLabel> = None;
    assert_eq!(
        unsafe { page.add_label(0.3886, 0.1367, 0, LpStrSlice::from_str("初翻一"), &mut lbl1) },
        S_OK
    );
    let lbl1 = lbl1.unwrap();
    assert_eq!(
        unsafe { lbl1.set_proofread_text(LpStrSlice::from_str("未确认的校对草稿")) },
        S_OK
    );
    assert!(!unsafe { lbl1.is_proofread_confirmed() });
    assert_eq!(
        get_string(|out| unsafe { lbl1.get_effective_text(out) }),
        "初翻一"
    );

    let mut lbl2: Option<ILpLabel> = None;
    assert_eq!(
        unsafe { page.add_label(0.0604, 0.8217, 1, LpStrSlice::from_str("初翻二"), &mut lbl2) },
        S_OK
    );
    let lbl2 = lbl2.unwrap();
    assert_eq!(
        unsafe { lbl2.set_proofread_text(LpStrSlice::from_str("校对定稿\n第二行")) },
        S_OK
    );
    assert_eq!(unsafe { lbl2.set_proofread_confirmed(true) }, S_OK);
    assert!(unsafe { lbl2.is_proofread_confirmed() });
    assert_eq!(
        get_string(|out| unsafe { lbl2.get_effective_text(out) }),
        "校对定稿\n第二行"
    );

    let lp_text = get_string(|out| unsafe { project.export_lp_text(out) });
    assert!(lp_text.contains("1,0\n-\n框内\n框外\n-\n测试备注\n"));
    assert!(lp_text.contains(">>>>>>>>[01.jpg]<<<<<<<<\n"));
    assert!(lp_text.contains("----------------[1]----------------[0.3886,0.1367,1]\n初翻一\n"));
    assert!(
        lp_text.contains("----------------[2]----------------[0.0604,0.8217,2]\n校对定稿\n第二行\n")
    );
    assert!(!lp_text.contains("未确认的校对草稿"));
    assert!(!lp_text.contains("初翻二"));

    let json_text = get_string(|out| unsafe { project.export_json(out) });
    let loaded = load_json(&json_text).expect("load_json should succeed");
    assert_eq!(
        get_string(|out| unsafe { loaded.get_comment(out) }),
        "测试备注"
    );

    let mut loaded_page: Option<ILpPage> = None;
    assert_eq!(unsafe { loaded.get_page(0, &mut loaded_page) }, S_OK);
    let loaded_page = loaded_page.unwrap();
    assert_eq!(unsafe { loaded_page.label_count() }, 2);

    let mut l1: Option<ILpLabel> = None;
    let mut l2: Option<ILpLabel> = None;
    assert_eq!(unsafe { loaded_page.get_label(0, &mut l1) }, S_OK);
    assert_eq!(unsafe { loaded_page.get_label(1, &mut l2) }, S_OK);
    let (l1, l2) = (l1.unwrap(), l2.unwrap());

    assert_eq!(
        get_string(|out| unsafe { l1.get_translation(out) }),
        "初翻一"
    );
    assert_eq!(
        get_string(|out| unsafe { l1.get_proofread_text(out) }),
        "未确认的校对草稿"
    );
    assert!(!unsafe { l1.is_proofread_confirmed() });

    assert_eq!(
        get_string(|out| unsafe { l2.get_translation(out) }),
        "初翻二"
    );
    assert_eq!(
        get_string(|out| unsafe { l2.get_proofread_text(out) }),
        "校对定稿\n第二行"
    );
    assert!(unsafe { l2.is_proofread_confirmed() });

    let tmp_dir = std::env::temp_dir().join("labelplus_sdk_test");
    let _ = std::fs::create_dir_all(&tmp_dir);
    let json_path = tmp_dir.join("project.lpproj.json");
    let lp_path = tmp_dir.join("export.txt");

    let json_path_str = json_path.to_str().unwrap();
    let lp_path_str = lp_path.to_str().unwrap();

    assert_eq!(
        unsafe { project.save_json_file(LpStrSlice::from_str(json_path_str)) },
        S_OK
    );
    assert_eq!(
        unsafe { project.export_lp_file(LpStrSlice::from_str(lp_path_str)) },
        S_OK
    );

    let from_json_file = load_json_file(&json_path).expect("load_json_file should succeed");
    assert_eq!(unsafe { from_json_file.page_count() }, 1);

    let from_lp_file = import_lp_file(&lp_path).expect("import_lp_file should succeed");
    let mut re_page: Option<ILpPage> = None;
    assert_eq!(unsafe { from_lp_file.get_page(0, &mut re_page) }, S_OK);
    let re_page = re_page.unwrap();
    let mut re_l2: Option<ILpLabel> = None;
    assert_eq!(unsafe { re_page.get_label(1, &mut re_l2) }, S_OK);
    let re_l2 = re_l2.unwrap();
    assert_eq!(
        get_string(|out| unsafe { re_l2.get_translation(out) }),
        "校对定稿\n第二行"
    );
    assert_eq!(
        get_string(|out| unsafe { re_l2.get_proofread_text(out) }),
        ""
    );
    assert!(!unsafe { re_l2.is_proofread_confirmed() });

    let _ = std::fs::remove_file(&json_path);
    let _ = std::fs::remove_file(&lp_path);
}

#[test]
fn import_lp_text_with_bom_and_crlf_and_ffi_entrypoints() {
    let raw = "\u{FEFF}1,0\r\n-\r\n框内\r\n框外\r\n-\r\n示例导出备注\r\n\r\n\r\n>>>>>>>>[01.jpg]<<<<<<<<\r\n----------------[1]----------------[0.3886,0.1367,1]\r\n第一行—\r\n第二行…\r\n\r\n----------------[2]----------------[0.0604,0.8217,2]\r\n另一段文本——\r\n\r\n\r\n>>>>>>>>[empty.jpg]<<<<<<<<\r\n";

    let mut project: Option<ILpProject> = None;
    assert_eq!(
        unsafe { lp_project_import_lp_text(LpStrSlice::from_str(raw), &mut project) },
        S_OK
    );
    let project = project.unwrap();

    assert_eq!(unsafe { project.category_count() }, 2);
    assert_eq!(
        get_string(|out| unsafe { project.get_comment(out) }),
        "示例导出备注"
    );
    assert_eq!(unsafe { project.page_count() }, 2);

    let mut p0: Option<ILpPage> = None;
    assert_eq!(unsafe { project.get_page(0, &mut p0) }, S_OK);
    let p0 = p0.unwrap();
    assert_eq!(unsafe { p0.label_count() }, 2);

    let mut l0: Option<ILpLabel> = None;
    assert_eq!(unsafe { p0.get_label(0, &mut l0) }, S_OK);
    let l0 = l0.unwrap();
    assert!((unsafe { l0.get_x() } - 0.3886).abs() < 1e-6);
    assert!((unsafe { l0.get_y() } - 0.1367).abs() < 1e-6);
    assert_eq!(unsafe { l0.get_category_index() }, 0);
    assert_eq!(
        get_string(|out| unsafe { l0.get_translation(out) }),
        "第一行—\n第二行…"
    );
    assert_eq!(get_string(|out| unsafe { l0.get_proofread_text(out) }), "");
    assert!(!unsafe { l0.is_proofread_confirmed() });

    let mut p1: Option<ILpPage> = None;
    assert_eq!(unsafe { project.get_page(1, &mut p1) }, S_OK);
    assert_eq!(unsafe { p1.unwrap().label_count() }, 0);

    let mut blank: Option<ILpProject> = None;
    assert_eq!(unsafe { lp_project_create(&mut blank) }, S_OK);
    assert_eq!(unsafe { blank.unwrap().category_count() }, 2);

    let mut bad: Option<ILpProject> = None;
    assert_eq!(
        unsafe { lp_project_import_lp_text(LpStrSlice::from_str("not valid lp"), &mut bad) },
        LP_E_FORMAT
    );
    assert_eq!(
        unsafe { lp_project_load_json(LpStrSlice::from_str("{bad json"), &mut bad) },
        LP_E_FORMAT
    );
}

#[test]
fn lp_text_export_and_reimport_roundtrip() {
    let raw = "1,0\n-\n框内\n框外\n-\n示例备注\n\n\n>>>>>>>>[01.jpg]<<<<<<<<\n----------------[1]----------------[0.25,0.5,1]\n第一页文本\n\n\n>>>>>>>>[02.jpg]<<<<<<<<\n----------------[1]----------------[0.75,0.25,2]\n第二页第一行\n第二页第二行\n";

    let project = import_lp_text(raw).expect("import_lp_text should succeed");
    assert_eq!(unsafe { project.category_count() }, 2);
    assert_eq!(unsafe { project.page_count() }, 2);

    let exported = get_string(|out| unsafe { project.export_lp_text(out) });
    let reimported = import_lp_text(&exported).expect("re-import of exported LP text failed");
    assert_eq!(unsafe { reimported.page_count() }, 2);

    let mut last_page: Option<ILpPage> = None;
    assert_eq!(unsafe { reimported.get_page(1, &mut last_page) }, S_OK);
    let last_page = last_page.unwrap();
    assert_eq!(
        get_string(|out| unsafe { last_page.get_name(out) }),
        "02.jpg"
    );

    let mut last_label: Option<ILpLabel> = None;
    assert_eq!(unsafe { last_page.get_label(0, &mut last_label) }, S_OK);
    let last_label = last_label.unwrap();
    assert_eq!(unsafe { last_label.get_category_index() }, 1);
    assert_eq!(
        get_string(|out| unsafe { last_label.get_translation(out) }),
        "第二页第一行\n第二页第二行"
    );
    assert!(!unsafe { last_label.is_proofread_confirmed() });
    assert_eq!(
        get_string(|out| unsafe { last_label.get_proofread_text(out) }),
        ""
    );
}

mod errors;
mod silverbullet_plug_api;
mod util;
mod plug;

use std::collections::HashMap;

use tap::prelude::*;

use wasm_bindgen::prelude::*;

use crate::{
    errors::{inv, oinv}, plug::{cluster::index_space_for_clusters, sbmarkdown::{NoteUrl, NoteUrlTokenTree}}, silverbullet_plug_api::{
        editor::{self, flash_notification},
        space,
        types::index::NotificationType,
    }, util::{
        basic_types::Either, js_value_conv::js_value_try_convert_to, logging::console_log, scan::scan_at_a_substr, util::set_panic_hook
    }
};

// -------------------------------------------------------------------------------------------------
// -- commands --
// -------------------------------------------------------------------------------------------------

#[wasm_bindgen]
pub async fn open_mainnote() {
    flash_notification("(4) TODO", NotificationType::Warning).await;

    let (records, sus_paths) = index_space_for_clusters().await;

    if sus_paths.len() != 0 {
        flash_notification("Invalid clusters detected. See console.", NotificationType::Warning).await;

        for (i, sus_path) in sus_paths.iter().enumerate() {
            let s = sus_path.to_string_lossy();
            console_log(&format!("{i}: Invalid Cluster: {s}"));
        }
    }

    for (i, record) in records.iter().enumerate() {
        console_log(&format!("{i} record: {record:?}"));
    }

    // editor::open_search_panel().await;
    // editor::open_page_navigator("page").await;

    let mut change_map: HashMap<String, JsValue> = HashMap::new();
    change_map.insert("type".to_owned(), "start-navigate".into());
    change_map.insert("mode".to_owned(), "page".into());
    editor::dispatch(inv(js_value_try_convert_to(change_map))).await;
}

#[wasm_bindgen]
pub async fn open_subnote() {
    flash_notification("(0) TODO", NotificationType::Warning).await;
}

#[wasm_bindgen]
pub async fn open_subnote_archived() {
    flash_notification("(0) TODO", NotificationType::Warning).await;
}

#[wasm_bindgen]
pub async fn open_mainnote_archived() {
    flash_notification("(0) TODO", NotificationType::Warning).await;
}

#[wasm_bindgen]
pub async fn copy_current_page_url() {
    let opt_pm = editor::get_current_page_meta().await;
    if opt_pm.is_none() {
        flash_notification("Not currently in a *.md file", NotificationType::Error).await;
        return;
    }
    let pm = oinv(opt_pm);
    console_log(&format!("pm: {pm:?}"));

    editor::copy_to_clipboard(Either::Left(&pm.name)).await;
}

#[wasm_bindgen]
pub async fn make_note_link_absolute() {
    init();

    let opt_line = get_cur_cursor_line().await;
    if opt_line.is_none() {
        flash_notification("Could not get line under cursor", NotificationType::Error).await;
        return;
    }
    let line = oinv(opt_line);
    console_log(&format!("current line: {line}"));

    let res_scan = scan_at_a_substr::<NoteUrlTokenTree>(&line);
    if let Err(_) = res_scan {
        flash_notification("Could not parse NoteUrl", NotificationType::Error).await;
        return;
    }
    let (i, l, expr) = inv(res_scan);
    let note_url: NoteUrl = (expr, &line[i..]).into();
    // console_log(&format!("note_url: {note_url:?}"));

    let all_page_names = space::list_pages()
        .await
        .into_iter()
        .map(|fm| fm.name)
        .collect::<Vec<_>>();

    let matching_page_names = all_page_names
        .iter()
        .filter(|name| name.ends_with(&note_url.path.replace(".md", "")))
        .collect::<Vec<_>>();

    if matching_page_names.len() == 0 {
        flash_notification("Could not find a matching page name", NotificationType::Error).await;
        return;
    } 
    
    if matching_page_names.len() > 1 {
        flash_notification("Cannot decide: there are multiple matching page names. See Console.", NotificationType::Error).await;
        for (i, name) in matching_page_names.iter().enumerate() {
            console_log(&format!("{i} conflicting page path: {name}"));
        }
        return;
    } 

    let matching_page_name = matching_page_names[0];


    // Now just replace the link in the NoteUrl with the matching page name

    let new_note_url = NoteUrl { 
        path: matching_page_name.clone(), 
        opt_header: note_url.opt_header, 
        opt_title: note_url.opt_title 
    };

    let new_line = line.replace(&line[i..i + l], &format!("{new_note_url}"));

    console_log(&format!("new_line: {new_line}"));

    // Update the page in a diff way

    let page_text = editor::get_text().await
        .replace(&line, &new_line);

    editor::set_text(&page_text, false).await;

    flash_notification(
        "Made note url space relative!",
        NotificationType::Info,
    )
    .await;
}

#[wasm_bindgen]
pub async fn greet() {
    init();

    flash_notification("(0) Hi Rust!", NotificationType::Info).await;
}

// -------------------------------------------------------------------------------------------------

fn init() {
    set_panic_hook();
}

pub async fn get_cur_cursor_line() -> Option<String> {
    let file_content = editor::get_text().await;

    let file_chars = file_content.chars().collect::<Vec<_>>();

    let new_lines = file_chars
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == '\n')
        .collect::<Vec<_>>();

    let cursor_pos = editor::get_cursor().await as usize;

    assert!(cursor_pos < file_chars.len());

    // Find the boundary '\n' around the character left and right, this constitutes the current line.

    let (opt_before_idx, opt_after_idx) = {
        let mut mut_before_idx = None;
        let mut mut_after_idx = None;

        for (i, _) in new_lines {
            if i < cursor_pos {
                mut_before_idx = Some(i);
            }
            if i >= cursor_pos {
                mut_after_idx = Some(i);
                break;
            }
        }

        (mut_before_idx, mut_after_idx)
    };

    console_log(&format!("A16"));
    if let Some(before_idx) = opt_before_idx {
        if let Some(after_idx) = opt_after_idx {
            (&file_chars[before_idx..=after_idx])
                .into_iter()
                .collect::<String>()
                .pipe(Some)
        } else {
            // File has no lines
            None
        }
    } else {
        if let Some(after_idx) = opt_after_idx {
            // It is the first line

            (&file_chars[0..=after_idx])
                .into_iter()
                .collect::<String>()
                .pipe(Some)
        } else {
            // File has no lines
            None
        }
    }
}

// ---

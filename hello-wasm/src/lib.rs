mod errors;
mod util;
mod silverbullet_plug_api;

use tap::prelude::*;

use wasm_bindgen::prelude::*;

use crate::{silverbullet_plug_api::{editor::{self, flash_notification}, types::index::NotificationType}, util::{logging::console_log, util::set_panic_hook}};


fn init() {
    set_panic_hook();
}

#[wasm_bindgen]
pub async fn greet() {
    init();

    flash_notification("(0) Hi Rust!", NotificationType::Info).await;
}



#[wasm_bindgen]
pub async fn make_note_link_absolute() {
    init();

    flash_notification("(2) We're not doing anything yet", NotificationType::Warning).await;

    console_log(&format!("A00"));
    let opt_line = get_cur_cursor_line().await;
    console_log(&format!("A01"));

    match opt_line {
        Some(line) => {
            console_log(&format!("A03a"));
            console_log(&format!("current line: {line}"));
            console_log(&format!("A04a"));
        },
        None => {
            console_log(&format!("A03b"));
            console_log(&format!("We couldn't find a line"));
            console_log(&format!("A04b"));
        },
    }
}

// ---

pub async fn get_cur_cursor_line() -> Option<String> {
    console_log(&format!("A10"));
    let file_content = editor::get_text().await;

    console_log(&format!("A11"));
    let file_chars = file_content
        .chars()
        .collect::<Vec<_>>();

    console_log(&format!("A12"));
    let new_lines = file_chars
        .iter()
        .enumerate()
        .filter(|(_, c)| **c == '\n')
        .collect::<Vec<_>>();

    console_log(&format!("A13"));
    let cursor_pos = editor::get_cursor().await as usize;

    console_log(&format!("A14"));
    assert!(cursor_pos < file_chars.len());

    // Find the boundary '\n' around the character left and right, this constitutes the current line.

    console_log(&format!("A15"));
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
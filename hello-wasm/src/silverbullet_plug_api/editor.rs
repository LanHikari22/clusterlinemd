//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/editor.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes various editor utilities.
//! Important: These syscalls are only available in the client.

/**
 * Returns the name of the page or document currently open in the editor.
 * @returns the current page name
 */
// export function getCurrentPage(): Promise<string> {
//   return syscall("editor.getCurrentPage");
// }
use std::convert::TryInto;

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::{inv, oinv}, silverbullet_plug_api::types::{
        client::{FilterOption, UploadFile},
        index::{NotificationType, PageMeta, Ref, SBPath, Selection},
    }, util::{
        basic_types::Either,
        js_value_conv::{
            js_value_try_convert_from, js_value_try_convert_to,
            js_value_try_convert_to_and_keep_vec,
        },
        num::try_convert_f64_to_u64,
    }
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getCurrentPage() -> String;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getCurrentPageMeta() -> Option<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getCurrentPath() -> String;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getRecentlyOpenedPages() -> Vec<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getCurrentEditor() -> String;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getText() -> String;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn setText(newText: &str, isolateHistory: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getCursor() -> f64;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getSelection() -> JsValue;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn setSelection(from: f64, to: f64);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn invokeCommand(name: &str, args: Vec<String>) -> JsValue;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn save();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn navigate(_ref: JsValue, replaceState: bool, newWindow: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openPageNavigator(mode: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openCommandPalette();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadPage();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn forceLint();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadUI();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn rebuildEditorState();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadConfigAndCommands();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openUrl(url: &str, existingWindow: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn newWindow();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn goHistory(delta: f64);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn downloadFile(filename: &str, dataUrl: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn uploadFile(accept: Option<String>, capture: Option<String>) -> JsValue;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn flashNotification(message: &str, typ: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn filterBox(label: &str, options: &[JsValue], helpText: &str, placeHolder: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn showPanel(id: &str, mode: f64, html: JsValue, script: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn hidePanel(id: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn focus();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn showProgress(progressPercentage: Option<f64>, progressType: Option<String>);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn insertAtPos(text: &str, pos: f64);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn replaceRange(from: f64, to: f64, text: &str);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveCursor(pos: f64, center: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveCursorToLine(line: f64, column: f64, center: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn insertAtCursor(text: &str, scrollIntoView: bool, cursorPlaceHolder: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn dispatch(change: JsValue);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn prompt(message: &str, defaultValue: &str) -> Option<String>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn confirm(message: &str) -> bool;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn alert(message: &str) -> bool;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getUiOption(key: &str) -> Option<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn setUiOption(key: &str, value: JsValue);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn fold();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn unfold();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn toggleFold();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn foldAll();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn unfoldAll();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn undo();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn redo();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openSearchPanel();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn copyToClipboard(data: JsValue);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteLine();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectAll();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn indentMore();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn indentLess();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn toggleComment();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveLineUp();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveLineDown();
        // Cursor motion syscalls (wrappers around @codemirror/commands functions)
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorCharLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorCharRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorGroupLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorGroupRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineBoundaryLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineBoundaryRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineStart();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineEnd();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorDocStart();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorDocEnd();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineUp();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorLineDown();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorPageUp();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn cursorPageDown();
        // Selection-extending motions
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectCharLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectCharRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectGroupLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectGroupRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineBoundaryLeft();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineBoundaryRight();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineStart();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineEnd();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectDocStart();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectDocEnd();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineUp();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectLineDown();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectPageUp();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectPageDown();
        // Delete
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteCharBackward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteCharForward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteGroupBackward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteGroupForward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteLineBoundaryBackward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteLineBoundaryForward();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn transposeChars();
        // Enter: accepts completion if popup open, else inserts newline
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn insertNewline();
        // Completion popup
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn acceptCompletion() -> bool;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn startCompletion();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn closeCompletion();
        // Vim-mode specific syscalls
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn vimEx(exCommand: &str) -> JsValue;
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn configureVimMode() -> JsValue;
        // Document editor specific syscalls
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn sendMessage(typ: &str, data: Option<JsValue>);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn isMobile() -> bool;
    }
}

/// Returns the name of the page or document currently open in the editor.
pub async fn get_current_page() -> String {
    imported::getCurrentPage().await
}

/// Returns the meta data of the page or document currently open in the editor.
pub async fn get_current_page_meta() -> Option<PageMeta> {
    let opt_jv = imported::getCurrentPageMeta().await;
    if let Some(jv) = opt_jv {
        let page_meta: PageMeta = inv((&jv).try_into());

        Some(page_meta)
    } else {
        None
    }
}

/// Returns the path of the page or document currently open in the editor.
pub async fn get_current_path() -> SBPath {
    let s = imported::getCurrentPath().await;

    let sbpath = oinv(SBPath::new(&s));

    sbpath
}

pub async fn get_recently_opened_pages() -> Vec<PageMeta> {
    let page_metas = imported::getRecentlyOpenedPages()
        .await
        .into_iter()
        .map(|v| inv(TryInto::<PageMeta>::try_into(&v)))
        .collect::<Vec<_>>();

    page_metas
}

/// Returns the name of the currently open editor.
pub async fn get_current_editor() -> String {
    imported::getCurrentEditor().await
}

/// Returns the full text of the currently open page
pub async fn get_text() -> String {
    imported::getText().await
}

/// This updates the editor text, but in a minimal-diff way:
/// it compares the current editor text with the new text, and only sends the changes to the editor, thereby preserving cursor location
pub async fn set_text(new_text: &str, isolate_history: bool) {
    imported::setText(new_text, isolate_history).await
}

/// Returns the position (in # of characters (as UTF-16 units in js, and in rust, UTF-8 units)
/// from the beginning of the file) of the cursor in the editor
pub async fn get_cursor() -> u64 {
    oinv(try_convert_f64_to_u64(imported::getCursor().await))
}

pub async fn get_selection() -> Selection {
    imported::getSelection().await
        .try_into()
        .pipe(inv)
}

/**
 * Sets the position of the cursor in the editor
 * @param from the start position of the selection
 * @param to the end position of the selection
 */
pub async fn set_selection(from: f64, to: f64) {
    imported::setSelection(from, to).await
}

/**
 * Invoke a client command by name
 * Note: only available on the client
 * @param name name of the command
 * @param args arguments to pass to the command
 */
pub async fn invoke_command(name: &str, args: Vec<String>) -> JsValue {
    imported::invokeCommand(name, args).await
}

/**
 * Forces a save of the current page
 */
pub async fn save() {
    imported::save().await
}

/**
 * Navigates to the specified page reference
 * @param pageRef the page reference to navigate to
 * @param replaceState whether to replace the current history state in the browser history
 * @param newWindow whether to open the page in a new window
 */
pub async fn navigate(
    _ref: Either<Ref, &str>,
    replace_state: bool,
    new_window: bool,
) {
    imported::navigate(inv(js_value_try_convert_to(_ref)), replace_state, new_window)
        .await
}

/**
 * Opens the page navigator
 * @param mode the mode to open the navigator in
 */
pub async fn open_page_navigator(mode: &str) {
    imported::openPageNavigator(mode).await
}
/**
 * Opens the command palette
 */
pub async fn open_command_palette() {
    imported::openCommandPalette().await
}
/**
 * Force reloads the current page
 */
pub async fn reload_page() {
    imported::reloadPage().await
}
/** Useful when a plug toggles a piece of state that lint subscribers consult. */
pub async fn force_lint() {
    imported::forceLint().await
}
/**
 * Force reloads the browser UI
 */
pub async fn reload_ui() {
    imported::reloadUI().await
}
/**
 * Rebuilds the editor state to ensure the dispatch updates the state.
 */
pub async fn rebuild_editor_state() {
    imported::rebuildEditorState().await
}
/**
 * Reloads the config and commands, also in the server
 */
pub async fn reload_config_and_commands() {
    imported::reloadConfigAndCommands().await
}
/**
 * Opens the specified URL in the browser
 * @param url the URL to open
 * @param existingWindow whether to open the URL in an existing window
 */
pub async fn open_url(url: &str, existing_window: bool) {
    imported::openUrl(url, existing_window).await
}
pub async fn new_window() {
    imported::newWindow().await
}
/**
 * This is calling the `go()` method from the History Web API.
 * @param delta Position in history to move to relative to the current page,
 * where a negative value moves backwards, and positive forwards
 */
pub async fn go_history(delta: f64) {
    imported::goHistory(delta).await
}
/**
 * Force the client to download the file in dataUrl with filename as file name
 * @param filename the name of the file to download
 * @param dataUrl the dataUrl of the file to download
 */
pub async fn download_file(filename: &str, data_url: &str) {
    imported::downloadFile(filename, data_url).await
}

/**
 * Triggers the browser's native file upload dialog/popup
 * @param accept the file types to accept
 * @param capture the capture mode for the file input
 */
pub async fn upload_file(
    accept: Option<String>,
    capture: Option<String>,
) -> UploadFile {
    imported::uploadFile(accept, capture)
        .await
        .pipe(|value| inv(js_value_try_convert_from::<UploadFile>(&value)))
}

/**
 * Shows a flash notification to the user (top right corner)
 * @param message the message to show
 * @param type the type of notification to show
 */
pub async fn flash_notification(message: &str, typ: NotificationType) {
    let notif_type_name = Into::<&'static str>::into(typ).to_lowercase();

    imported::flashNotification(message, &notif_type_name).await
}

/**
 * Exposes a filter box UI (similar to the page navigator and command palette)
 * @param label the label to show left of the input box
 * @param options the options to show and to filter on
 * @param helpText the help text to show below the input box
 * @param placeHolder the placeholder text to show in the input box
 */
pub async fn filter_box(
    label: &str,
    options: Vec<FilterOption>,
    help_text: &str,
    place_holder: &str,
)  {
    imported::filterBox(
        label,
        &inv(js_value_try_convert_to_and_keep_vec(options)),
        help_text,
        place_holder,
    )
    .await
}

/**
 * Shows a panel in the editor
 * @param id the location of the panel to show
 * @param mode the mode or "size" of the panel (unknown constraints; assume u64)
 * @param html the html content of the panel
 * @param script the script content of the panel
 */
pub async fn show_panel(id: &str, mode: f64, html: JsValue, script: &str) {
    imported::showPanel(id, mode, html, script).await
}
/**
 * Hides a panel in the editor
 * @param id the location of the panel to hide
 */
pub async fn hide_panel(id: &str) {
    imported::hidePanel(id).await
}
/**
 * Returns focus to the main editor.
 */
pub async fn focus() {
    imported::focus().await
}
pub async fn show_progress(progress_percentage: Option<f64>, progress_type: Option<String>) {
    imported::showProgress(progress_percentage, progress_type).await
}
/**
 * Insert text at the specified position into the editor
 * @param text the text to insert
 * @param pos
 */
pub async fn insert_at_pos(text: &str, pos: f64) {
    imported::insertAtPos(text, pos).await
}
/**
 * Replace the text in the specified range in the editor
 * @param from the start position of the range
 * @param to the end position of the range
 * @param text the text to replace with
 */
pub async fn replace_range(from: f64, to: f64, text: &str) {
    imported::replaceRange(from, to, text).await
}
/**
 * Move the cursor to the specified position in the editor
 * @param pos the position to move the cursor to
 * @param center whether to center the cursor in the editor after moving
 */
pub async fn move_cursor(pos: f64, center: bool) {
    imported::moveCursor(pos, center).await
}
/**
 * Move the cursor to the specified line and column in the editor
 * @param line the line number to move the cursor to
 * @param column the column number to move the cursor to
 * @param center whether to center the cursor in the editor after moving
 */
pub async fn move_cursor_to_line(line: f64, column: f64, center: bool) {
    imported::moveCursorToLine(line, column, center).await
}
/**
 * Insert text at the cursor position in the editor
 * @param text the text to insert
 */
pub async fn insert_at_cursor(text: &str, scroll_into_view: bool, cursor_place_holder: bool) {
    imported::insertAtCursor(text, scroll_into_view, cursor_place_holder).await
}

/**
 * Dispatch a CodeMirror transaction: https://codemirror.net/docs/ref/#state.Transaction
 */
pub async fn dispatch(change: JsValue) {
    imported::dispatch(change).await
}
/**
 * Prompt the user for text input
 * @param message the message to show in the prompt
 * @param defaultValue a default value pre-filled in the prompt
 */
pub async fn prompt(message: &str, default_value: &str) -> Option<String> {
    imported::prompt(message, default_value).await
}
/**
 * Prompt the user for confirmation
 * @param message the message to show in the confirmation dialog
 */
pub async fn confirm(message: &str) -> bool {
    imported::confirm(message).await
}
/**
 * Corresponds to system alert. Displays a dialog box the user has
 * to dismiss.
 */
pub async fn alert(message: &str) -> bool {
    imported::alert(message).await
}
/**
 * Get the value of a UI option
 * @param key the key of the UI option to get
 */
pub async fn get_ui_option(key: &str) -> Option<JsValue> {
    imported::getUiOption(key).await
}
/**
 * Set the value of a UI option
 * @param key the key of the UI option to set
 * @param value the value to set the UI option to
 */
pub async fn set_ui_option(key: &str, value: JsValue) {
    imported::setUiOption(key, value).await
}
/**
 * Perform a fold at the current cursor position
 */
pub async fn fold() {
    imported::fold().await
}
/**
 * Perform an unfold at the current cursor position
 */
pub async fn unfold() {
    imported::unfold().await
}
/**
 * Toggle the fold at the current cursor position
 */
pub async fn toggle_fold() {
    imported::toggleFold().await
}
/**
 * Fold all code blocks in the editor
 */
pub async fn fold_all() {
    imported::foldAll().await
}
/**
 * Unfold all code blocks in the editor
 */
pub async fn unfold_all() {
    imported::unfoldAll().await
}
/**
 * Perform an undo operation of the last edit in the editor
 */
pub async fn undo() {
    imported::undo().await
}
/**
 * Perform a redo operation of the last undo in the editor
 */
pub async fn redo() {
    imported::redo().await
}
/**
 * Open the editor's native search panel
 */
pub async fn open_search_panel() {
    imported::openSearchPanel().await
}

/**
 * Copy the specified data to the clipboard
 * @param data the data to copy
 */
pub async fn copy_to_clipboard(data: Either<&str, web_sys::Blob>)  {
    let raw_data: JsValue = match data {
        Either::Left(l) => l.into(),
        Either::Right(r) => r.into(),
    };
    imported::copyToClipboard(raw_data).await
}

/**
 * Delete the current line in the editor
 */
pub async fn delete_line() {
    imported::deleteLine().await
}
/**
 * Select the entire document
 */
pub async fn select_all() {
    imported::selectAll().await
}
/**
 * Increase indentation of the current line or selection
 */
pub async fn indent_more() {
    imported::indentMore().await
}
/**
 * Decrease indentation of the current line or selection
 */
pub async fn indent_less() {
    imported::indentLess().await
}
/**
 * Comment or uncomment the current line in the editor
 */
pub async fn toggle_comment() {
    imported::toggleComment().await
}
pub async fn move_line_up() {
    imported::moveLineUp().await
}
pub async fn move_line_down() {
    imported::moveLineDown().await
}
// Cursor motion syscalls (wrappers around @codemirror/commands functions)
pub async fn cursor_char_left() {
    imported::cursorCharLeft().await
}
pub async fn cursor_char_right() {
    imported::cursorCharRight().await
}
pub async fn cursor_group_left() {
    imported::cursorGroupLeft().await
}
pub async fn cursor_group_right() {
    imported::cursorGroupRight().await
}
pub async fn cursor_line_boundary_left() {
    imported::cursorLineBoundaryLeft().await
}
pub async fn cursor_line_boundary_right() {
    imported::cursorLineBoundaryRight().await
}
pub async fn cursor_line_start() {
    imported::cursorLineStart().await
}
pub async fn cursor_line_end() {
    imported::cursorLineEnd().await
}
pub async fn cursor_doc_start() {
    imported::cursorDocStart().await
}
pub async fn cursor_doc_end() {
    imported::cursorDocEnd().await
}
pub async fn cursor_line_up() {
    imported::cursorLineUp().await
}
pub async fn cursor_line_down() {
    imported::cursorLineDown().await
}
pub async fn cursor_page_up() {
    imported::cursorPageUp().await
}
pub async fn cursor_page_down() {
    imported::cursorPageDown().await
}

// Selection-extending motions
pub async fn select_char_left() {
    imported::selectCharLeft().await
}
pub async fn select_char_right() {
    imported::selectCharRight().await
}
pub async fn select_group_left() {
    imported::selectGroupLeft().await
}
pub async fn select_group_right() {
    imported::selectGroupRight().await
}
pub async fn select_line_boundary_left() {
    imported::selectLineBoundaryLeft().await
}
pub async fn select_line_boundary_right() {
    imported::selectLineBoundaryRight().await
}
pub async fn select_line_start() {
    imported::selectLineStart().await
}
pub async fn select_line_end() {
    imported::selectLineEnd().await
}
pub async fn select_doc_start() {
    imported::selectDocStart().await
}
pub async fn select_doc_end() {
    imported::selectDocEnd().await
}
pub async fn select_line_up() {
    imported::selectLineUp().await
}
pub async fn select_line_down() {
    imported::selectLineDown().await
}
pub async fn select_page_up() {
    imported::selectPageUp().await
}
pub async fn select_page_down() {
    imported::selectPageDown().await
}

// Delete
pub async fn delete_char_backward() {
    imported::deleteCharBackward().await
}
pub async fn delete_char_forward() {
    imported::deleteCharForward().await
}
pub async fn delete_group_backward() {
    imported::deleteGroupBackward().await
}
pub async fn delete_group_forward() {
    imported::deleteGroupForward().await
}
pub async fn delete_line_boundary_backward() {
    imported::deleteLineBoundaryBackward().await
}
pub async fn delete_line_boundary_forward() {
    imported::deleteLineBoundaryForward().await
}
pub async fn transpose_chars() {
    imported::transposeChars().await
}

// Enter: accepts completion if popup open, else inserts newline
pub async fn insert_newline() {
    imported::insertNewline().await
}

// Completion popup
pub async fn accept_completion() -> bool {
    imported::acceptCompletion().await
}
pub async fn start_completion() {
    imported::startCompletion().await
}
pub async fn close_completion() {
    imported::closeCompletion().await
}

// Vim-mode specific syscalls

/**
 * Execute a Vim ex command
 * @param exCommand the ex command to execute
 */
pub async fn vim_ex(ex_command: &str) -> JsValue {
    imported::vimEx(ex_command).await
}
/**
 * Execute a vim config using the CodeMirror Vim Mode API
 */
pub async fn configure_vim_mode() -> JsValue {
    imported::configureVimMode().await
}

// Document editor specific syscalls

/**
 * Send a message - or event if you will - to the currently used document editor
 * @param type the message type, which can be listend to
 * @param data data attached to the message
 */
pub async fn send_message(typ: &str, data: Option<JsValue>) {
    imported::sendMessage(typ, data).await
}
/**
 * Check if the editor is running on a mobile device
 */
pub async fn is_mobile() -> bool {
    imported::isMobile().await
}

//! These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/editor.ts
//! Documentation from the method is taken from there, and
//! the license is included under licenses/silverbulletmd/silverbullet.
//!
//! Exposes various editor utilities.
//! Important: These syscalls are only available in the client.

use std::convert::TryInto;

use tap::prelude::*;
use wasm_bindgen::JsValue;

use crate::{
    errors::{inv, oinv},
    silverbullet_plug_api::types::{
        client::{FilterOption, UploadFile},
        index::{NotificationType, PageMeta, Ref, SBPath, Selection},
    },
    util::{
        basic_types::Either,
        js_value_conv::{
            js_value_try_convert_from, js_value_try_convert_to,
            js_value_try_convert_to_and_keep_vec,
        },
        num::try_convert_f64_to_u64,
    },
};

mod imported {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "@silverbulletmd/silverbullet/syscalls")]
    extern "C" {
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getCurrentPage() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getCurrentPageMeta() -> js_sys::Promise<Option<JsValue>>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getCurrentPath() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getRecentlyOpenedPages() -> js_sys::Promise<Vec<JsValue>>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getCurrentEditor() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getText() -> js_sys::Promise<String>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn setText(newText: &str, isolateHistory: bool) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getCursor() -> js_sys::Promise<f64>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getSelection() -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn setSelection(from: f64, to: f64) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn invokeCommand(name: &str, args: Vec<String>) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn save() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn navigate(_ref: JsValue, replaceState: bool, newWindow: bool) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn openPageNavigator(mode: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn openCommandPalette() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn reloadPage() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn forceLint() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn reloadUI() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn rebuildEditorState() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn reloadConfigAndCommands() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn openUrl(url: &str, existingWindow: bool) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn newWindow() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn goHistory(delta: f64) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn downloadFile(filename: &str, dataUrl: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn uploadFile(
            accept: Option<String>,
            capture: Option<String>,
        ) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn flashNotification(message: &str, typ: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn filterBox(
            label: &str,
            options: &[JsValue],
            helpText: &str,
            placeHolder: &str,
        ) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn showPanel(id: &str, mode: f64, html: JsValue, script: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn hidePanel(id: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn focus() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn showProgress(
            progressPercentage: Option<f64>,
            progressType: Option<String>,
        ) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn insertAtPos(text: &str, pos: f64) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn replaceRange(from: f64, to: f64, text: &str) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn moveCursor(pos: f64, center: bool) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn moveCursorToLine(line: f64, column: f64, center: bool) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn insertAtCursor(
            text: &str,
            scrollIntoView: bool,
            cursorPlaceHolder: bool,
        ) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn dispatch(change: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn prompt(message: &str, defaultValue: &str) -> js_sys::Promise<Option<String>>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn confirm(message: &str) -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn alert(message: &str) -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn getUiOption(key: &str) -> js_sys::Promise<Option<JsValue>>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn setUiOption(key: &str, value: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn fold() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn unfold() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn toggleFold() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn foldAll() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn unfoldAll() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn undo() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn redo() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn openSearchPanel() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn copyToClipboard(data: JsValue) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteLine() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectAll() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn indentMore() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn indentLess() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn toggleComment() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn moveLineUp() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn moveLineDown() -> js_sys::Promise<()>;
        // Cursor motion syscalls (wrappers around @codemirror/commands functions)
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorCharLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorCharRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorGroupLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorGroupRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineBoundaryLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineBoundaryRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineStart() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineEnd() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorDocStart() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorDocEnd() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineUp() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorLineDown() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorPageUp() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn cursorPageDown() -> js_sys::Promise<()>;
        // Selection-extending motions
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectCharLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectCharRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectGroupLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectGroupRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineBoundaryLeft() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineBoundaryRight() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineStart() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineEnd() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectDocStart() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectDocEnd() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineUp() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectLineDown() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectPageUp() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn selectPageDown() -> js_sys::Promise<()>;
        // Delete
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteCharBackward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteCharForward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteGroupBackward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteGroupForward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteLineBoundaryBackward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn deleteLineBoundaryForward() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn transposeChars() -> js_sys::Promise<()>;
        // Enter: accepts completion if popup open, else inserts newline
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn insertNewline() -> js_sys::Promise<()>;
        // Completion popup
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn acceptCompletion() -> js_sys::Promise<bool>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn startCompletion() -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn closeCompletion() -> js_sys::Promise<()>;
        // Vim-mode specific syscalls
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn vimEx(exCommand: &str) -> js_sys::Promise<JsValue>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn configureVimMode() -> js_sys::Promise<JsValue>;
        // Document editor specific syscalls
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn sendMessage(typ: &str, data: Option<JsValue>) -> js_sys::Promise<()>;
        #[wasm_bindgen(js_namespace = "editor")]
        pub fn isMobile() -> js_sys::Promise<bool>;
    }
}

/// Returns the name of the page or document currently open in the editor.
pub async fn get_current_page() -> String {
    imported::getCurrentPage().await.unwrap()
}

/// Returns the meta data of the page or document currently open in the editor.
pub async fn get_current_page_meta() -> Option<PageMeta> {
    let opt_jv = imported::getCurrentPageMeta().await.unwrap();
    if let Some(jv) = opt_jv {
        let page_meta: PageMeta = inv((&jv).try_into());

        Some(page_meta)
    } else {
        None
    }
}

/// Returns the path of the page or document currently open in the editor.
pub async fn get_current_path() -> SBPath {
    let s = imported::getCurrentPath().await.unwrap();

    let sbpath = oinv(SBPath::new(&s));

    sbpath
}

pub async fn get_recently_opened_pages() -> Vec<PageMeta> {
    let page_metas = imported::getRecentlyOpenedPages()
        .await
        .unwrap()
        .into_iter()
        .map(|v| inv(TryInto::<PageMeta>::try_into(&v)))
        .collect::<Vec<_>>();

    page_metas
}

/// Returns the name of the currently open editor.
pub async fn get_current_editor() -> String {
    imported::getCurrentEditor().await.unwrap()
}

/// Returns the full text of the currently open page
///
/// # Panics
pub async fn get_text() -> String {
    imported::getText().await.unwrap()
}

/// This updates the editor text, but in a minimal-diff way:
/// it compares the current editor text with the new text, and only sends the changes to the editor, thereby preserving cursor location
pub async fn set_text(new_text: &str, isolate_history: bool) {
    imported::setText(new_text, isolate_history).await.unwrap()
}

/// Returns the position (in # of characters (as UTF-16 units in js, and in rust, UTF-8 units)
/// from the beginning of the file) of the cursor in the editor
pub async fn get_cursor() -> u64 {
    oinv(try_convert_f64_to_u64(imported::getCursor().await.unwrap()))
}

pub async fn get_selection() -> Selection {
    imported::getSelection().await.unwrap().try_into().pipe(inv)
}

/**
 * Sets the position of the cursor in the editor
 * @param from the start position of the selection
 * @param to the end position of the selection
 */
pub async fn set_selection(from: f64, to: f64) {
    imported::setSelection(from, to).await.unwrap()
}

/**
 * Invoke a client command by name
 * Note: only available on the client
 * @param name name of the command
 * @param args arguments to pass to the command
 */
pub async fn invoke_command(name: &str, args: Vec<String>) -> JsValue {
    imported::invokeCommand(name, args).await.unwrap()
}

/**
 * Forces a save of the current page
 */
pub async fn save() {
    imported::save().await.unwrap()
}

/**
 * Navigates to the specified page reference
 * @param _ref the page reference to navigate to
 * @param replace_state whether to replace the current history state in the browser history
 * @param new_window whether to open the page in a new window
 */
pub async fn navigate(_ref: Either<Ref, &str>, replace_state: bool, new_window: bool) {
    imported::navigate(
        inv(js_value_try_convert_to(_ref)),
        replace_state,
        new_window,
    )
    .await
    .unwrap()
}

/**
 * Opens the page navigator
 * @param mode the mode to open the navigator in: "page", "meta", "document" or "all".
 */
pub async fn open_page_navigator(mode: &str) {
    imported::openPageNavigator(mode).await.unwrap()
}
/**
 * Opens the command palette
 */
pub async fn open_command_palette() {
    imported::openCommandPalette().await.unwrap()
}
/**
 * Force reloads the current page
 */
pub async fn reload_page() {
    imported::reloadPage().await.unwrap()
}
/** Useful when a plug toggles a piece of state that lint subscribers consult. */
pub async fn force_lint() {
    imported::forceLint().await.unwrap()
}
/**
 * Force reloads the browser UI
 */
pub async fn reload_ui() {
    imported::reloadUI().await.unwrap()
}
/**
 * Rebuilds the editor state to ensure the dispatch updates the state.
 */
pub async fn rebuild_editor_state() {
    imported::rebuildEditorState().await.unwrap()
}
/**
 * Reloads the config and commands, also in the server
 */
pub async fn reload_config_and_commands() {
    imported::reloadConfigAndCommands().await.unwrap()
}
/**
 * Opens the specified URL in the browser
 * @param url the URL to open
 * @param existingWindow whether to open the URL in an existing window
 */
pub async fn open_url(url: &str, existing_window: bool) {
    imported::openUrl(url, existing_window).await.unwrap()
}
pub async fn new_window() {
    imported::newWindow().await.unwrap()
}
/**
 * This is calling the `go()` method from the History Web API.
 * @param delta Position in history to move to relative to the current page,
 * where a negative value moves backwards, and positive forwards
 */
pub async fn go_history(delta: f64) {
    imported::goHistory(delta).await.unwrap()
}
/**
 * Force the client to download the file in dataUrl with filename as file name
 * @param filename the name of the file to download
 * @param dataUrl the dataUrl of the file to download
 */
pub async fn download_file(filename: &str, data_url: &str) {
    imported::downloadFile(filename, data_url).await.unwrap()
}

/**
 * Triggers the browser's native file upload dialog/popup
 * @param accept the file types to accept
 * @param capture the capture mode for the file input
 */
pub async fn upload_file(accept: Option<String>, capture: Option<String>) -> UploadFile {
    imported::uploadFile(accept, capture)
        .await
        .unwrap()
        .pipe(|value| inv(js_value_try_convert_from::<UploadFile>(&value)))
}

/**
 * Shows a flash notification to the user (top right corner)
 * @param message the message to show
 * @param type the type of notification to show
 */
pub async fn flash_notification(message: &str, typ: NotificationType) {
    let notif_type_name = Into::<&'static str>::into(typ).to_lowercase();

    imported::flashNotification(message, &notif_type_name)
        .await
        .unwrap()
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
) {
    imported::filterBox(
        label,
        &inv(js_value_try_convert_to_and_keep_vec(options)),
        help_text,
        place_holder,
    )
    .await
    .unwrap()
}

/**
 * Shows a panel in the editor
 * @param id the location of the panel to show
 * @param mode the mode or "size" of the panel (unknown constraints; assume u64)
 * @param html the html content of the panel
 * @param script the script content of the panel
 */
pub async fn show_panel(id: &str, mode: f64, html: JsValue, script: &str) {
    imported::showPanel(id, mode, html, script).await.unwrap()
}
/**
 * Hides a panel in the editor
 * @param id the location of the panel to hide
 */
pub async fn hide_panel(id: &str) {
    imported::hidePanel(id).await.unwrap()
}
/**
 * Returns focus to the main editor.
 */
pub async fn focus() {
    imported::focus().await.unwrap()
}
pub async fn show_progress(progress_percentage: Option<f64>, progress_type: Option<String>) {
    imported::showProgress(progress_percentage, progress_type)
        .await
        .unwrap()
}
/**
 * Insert text at the specified position into the editor
 * @param text the text to insert
 * @param pos
 */
pub async fn insert_at_pos(text: &str, pos: f64) {
    imported::insertAtPos(text, pos).await.unwrap()
}
/**
 * Replace the text in the specified range in the editor
 * @param from the start position of the range
 * @param to the end position of the range
 * @param text the text to replace with
 */
pub async fn replace_range(from: f64, to: f64, text: &str) {
    imported::replaceRange(from, to, text).await.unwrap()
}
/**
 * Move the cursor to the specified position in the editor
 * @param pos the position to move the cursor to
 * @param center whether to center the cursor in the editor after moving
 */
pub async fn move_cursor(pos: f64, center: bool) {
    imported::moveCursor(pos, center).await.unwrap()
}
/**
 * Move the cursor to the specified line and column in the editor
 * @param line the line number to move the cursor to
 * @param column the column number to move the cursor to
 * @param center whether to center the cursor in the editor after moving
 */
pub async fn move_cursor_to_line(line: f64, column: f64, center: bool) {
    imported::moveCursorToLine(line, column, center)
        .await
        .unwrap()
}
/**
 * Insert text at the cursor position in the editor
 * @param text the text to insert
 */
pub async fn insert_at_cursor(text: &str, scroll_into_view: bool, cursor_place_holder: bool) {
    imported::insertAtCursor(text, scroll_into_view, cursor_place_holder)
        .await
        .unwrap()
}

/**
 * Dispatch a CodeMirror transaction: https://codemirror.net/docs/ref/#state.Transaction
 */
pub async fn dispatch(change: JsValue) {
    imported::dispatch(change).await.unwrap()
}
/**
 * Prompt the user for text input
 * @param message the message to show in the prompt
 * @param defaultValue a default value pre-filled in the prompt
 */
pub async fn prompt(message: &str, default_value: &str) -> Option<String> {
    imported::prompt(message, default_value).await.unwrap()
}
/**
 * Prompt the user for confirmation
 * @param message the message to show in the confirmation dialog
 */
pub async fn confirm(message: &str) -> bool {
    imported::confirm(message).await.unwrap()
}
/**
 * Corresponds to system alert. Displays a dialog box the user has
 * to dismiss.
 */
pub async fn alert(message: &str) -> bool {
    imported::alert(message).await.unwrap()
}
/**
 * Get the value of a UI option
 * @param key the key of the UI option to get
 */
pub async fn get_ui_option(key: &str) -> Option<JsValue> {
    imported::getUiOption(key).await.unwrap()
}
/**
 * Set the value of a UI option
 * @param key the key of the UI option to set
 * @param value the value to set the UI option to
 */
pub async fn set_ui_option(key: &str, value: JsValue) {
    imported::setUiOption(key, value).await.unwrap()
}
/**
 * Perform a fold at the current cursor position
 */
pub async fn fold() {
    imported::fold().await.unwrap()
}
/**
 * Perform an unfold at the current cursor position
 */
pub async fn unfold() {
    imported::unfold().await.unwrap()
}
/**
 * Toggle the fold at the current cursor position
 */
pub async fn toggle_fold() {
    imported::toggleFold().await.unwrap()
}
/**
 * Fold all code blocks in the editor
 */
pub async fn fold_all() {
    imported::foldAll().await.unwrap()
}
/**
 * Unfold all code blocks in the editor
 */
pub async fn unfold_all() {
    imported::unfoldAll().await.unwrap()
}
/**
 * Perform an undo operation of the last edit in the editor
 */
pub async fn undo() {
    imported::undo().await.unwrap()
}
/**
 * Perform a redo operation of the last undo in the editor
 */
pub async fn redo() {
    imported::redo().await.unwrap()
}
/**
 * Open the editor's native search panel
 */
pub async fn open_search_panel() {
    imported::openSearchPanel().await.unwrap()
}

/**
 * Copy the specified data to the clipboard
 * @param data the data to copy
 */
pub async fn copy_to_clipboard(data: Either<&str, web_sys::Blob>) {
    let raw_data: JsValue = match data {
        Either::Left(l) => l.into(),
        Either::Right(r) => r.into(),
    };
    imported::copyToClipboard(raw_data).await.unwrap()
}

/**
 * Delete the current line in the editor
 */
pub async fn delete_line() {
    imported::deleteLine().await.unwrap()
}
/**
 * Select the entire document
 */
pub async fn select_all() {
    imported::selectAll().await.unwrap()
}
/**
 * Increase indentation of the current line or selection
 */
pub async fn indent_more() {
    imported::indentMore().await.unwrap()
}
/**
 * Decrease indentation of the current line or selection
 */
pub async fn indent_less() {
    imported::indentLess().await.unwrap()
}
/**
 * Comment or uncomment the current line in the editor
 */
pub async fn toggle_comment() {
    imported::toggleComment().await.unwrap()
}
pub async fn move_line_up() {
    imported::moveLineUp().await.unwrap()
}
pub async fn move_line_down() {
    imported::moveLineDown().await.unwrap()
}
// Cursor motion syscalls (wrappers around @codemirror/commands functions)
pub async fn cursor_char_left() {
    imported::cursorCharLeft().await.unwrap()
}
pub async fn cursor_char_right() {
    imported::cursorCharRight().await.unwrap()
}
pub async fn cursor_group_left() {
    imported::cursorGroupLeft().await.unwrap()
}
pub async fn cursor_group_right() {
    imported::cursorGroupRight().await.unwrap()
}
pub async fn cursor_line_boundary_left() {
    imported::cursorLineBoundaryLeft().await.unwrap()
}
pub async fn cursor_line_boundary_right() {
    imported::cursorLineBoundaryRight().await.unwrap()
}
pub async fn cursor_line_start() {
    imported::cursorLineStart().await.unwrap()
}
pub async fn cursor_line_end() {
    imported::cursorLineEnd().await.unwrap()
}
pub async fn cursor_doc_start() {
    imported::cursorDocStart().await.unwrap()
}
pub async fn cursor_doc_end() {
    imported::cursorDocEnd().await.unwrap()
}
pub async fn cursor_line_up() {
    imported::cursorLineUp().await.unwrap()
}
pub async fn cursor_line_down() {
    imported::cursorLineDown().await.unwrap()
}
pub async fn cursor_page_up() {
    imported::cursorPageUp().await.unwrap()
}
pub async fn cursor_page_down() {
    imported::cursorPageDown().await.unwrap()
}

// Selection-extending motions
pub async fn select_char_left() {
    imported::selectCharLeft().await.unwrap()
}
pub async fn select_char_right() {
    imported::selectCharRight().await.unwrap()
}
pub async fn select_group_left() {
    imported::selectGroupLeft().await.unwrap()
}
pub async fn select_group_right() {
    imported::selectGroupRight().await.unwrap()
}
pub async fn select_line_boundary_left() {
    imported::selectLineBoundaryLeft().await.unwrap()
}
pub async fn select_line_boundary_right() {
    imported::selectLineBoundaryRight().await.unwrap()
}
pub async fn select_line_start() {
    imported::selectLineStart().await.unwrap()
}
pub async fn select_line_end() {
    imported::selectLineEnd().await.unwrap()
}
pub async fn select_doc_start() {
    imported::selectDocStart().await.unwrap()
}
pub async fn select_doc_end() {
    imported::selectDocEnd().await.unwrap()
}
pub async fn select_line_up() {
    imported::selectLineUp().await.unwrap()
}
pub async fn select_line_down() {
    imported::selectLineDown().await.unwrap()
}
pub async fn select_page_up() {
    imported::selectPageUp().await.unwrap()
}
pub async fn select_page_down() {
    imported::selectPageDown().await.unwrap()
}

// Delete
pub async fn delete_char_backward() {
    imported::deleteCharBackward().await.unwrap()
}
pub async fn delete_char_forward() {
    imported::deleteCharForward().await.unwrap()
}
pub async fn delete_group_backward() {
    imported::deleteGroupBackward().await.unwrap()
}
pub async fn delete_group_forward() {
    imported::deleteGroupForward().await.unwrap()
}
pub async fn delete_line_boundary_backward() {
    imported::deleteLineBoundaryBackward().await.unwrap()
}
pub async fn delete_line_boundary_forward() {
    imported::deleteLineBoundaryForward().await.unwrap()
}
pub async fn transpose_chars() {
    imported::transposeChars().await.unwrap()
}

// Enter: accepts completion if popup open, else inserts newline
pub async fn insert_newline() {
    imported::insertNewline().await.unwrap()
}

// Completion popup
pub async fn accept_completion() -> bool {
    imported::acceptCompletion().await.unwrap()
}
pub async fn start_completion() {
    imported::startCompletion().await.unwrap()
}
pub async fn close_completion() {
    imported::closeCompletion().await.unwrap()
}

// Vim-mode specific syscalls

/**
 * Execute a Vim ex command
 * @param exCommand the ex command to execute
 */
pub async fn vim_ex(ex_command: &str) -> JsValue {
    imported::vimEx(ex_command).await.unwrap()
}
/**
 * Execute a vim config using the CodeMirror Vim Mode API
 */
pub async fn configure_vim_mode() -> JsValue {
    imported::configureVimMode().await.unwrap()
}

// Document editor specific syscalls

/**
 * Send a message - or event if you will - to the currently used document editor
 * @param type the message type, which can be listend to
 * @param data data attached to the message
 */
pub async fn send_message(typ: &str, data: Option<JsValue>) {
    imported::sendMessage(typ, data).await.unwrap()
}
/**
 * Check if the editor is running on a mobile device
 */
pub async fn is_mobile() -> bool {
    imported::isMobile().await.unwrap()
}

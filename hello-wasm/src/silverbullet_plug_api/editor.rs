// These are referencing to @silverbulletmd/silverbullet/plug-api/syscalls/editor.ts
/// Documentation from the method is taken from there, and
/// the license is included under licenses/silverbulletmd/silverbullet.

/**
 * Returns the name of the page or document currently open in the editor.
 * @returns the current page name
 */
// export function getCurrentPage(): Promise<string> {
//   return syscall("editor.getCurrentPage");
// }
use std::convert::TryInto;

use wasm_bindgen::prelude::*;

use crate::{
    errors::{
        JsValueConvertError, PageMetaConvertError, SBPlugApiInternalError, SBPlugapiInternalResult,
        SilverBulletSysCallsError,
    }, silverbullet_plug_api::types::{NotificationType, PageMeta, SBPath, Selection, internal_value_convert_error}, util::{
        jsvalue_conv::{self, js_value_try_from},
        num::{try_convert_f64_to_i64, try_convert_f64_to_u64},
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

        /**
         * Sets the position of the cursor in the editor
         * @param from the start position of the selection
         * @param to the end position of the selection
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn setSelection(from: f64, to: f64);
        /**
         * Invoke a client command by name
         * Note: only available on the client
         * @param name name of the command
         * @param args arguments to pass to the command
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn invokeCommand(name: &str, args: Vec<String>) -> JsValue;
        /**
         * Forces a save of the current page
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn save();
        /**
         * Navigates to the specified page reference
         * @param pageRef the page reference to navigate to
         * @param replaceState whether to replace the current history state in the browser history
         * @param newWindow whether to open the page in a new window
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn navigate(_ref: JsValue, replaceState: bool, newWindow: bool);
        /**
         * Opens the page navigator
         * @param mode the mode to open the navigator in
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openPageNavigator(mode: &str);
        /**
         * Opens the command palette
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openCommandPalette();
        /**
         * Force reloads the current page
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadPage();
        /** Useful when a plug toggles a piece of state that lint subscribers consult. */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn forceLint();
        /**
         * Force reloads the browser UI
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadUI();
        /**
         * Rebuilds the editor state to ensure the dispatch updates the state.
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn rebuildEditorState();
        /**
         * Reloads the config and commands, also in the server
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn reloadConfigAndCommands();
        /**
         * Opens the specified URL in the browser
         * @param url the URL to open
         * @param existingWindow whether to open the URL in an existing window
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openUrl(url: &str, existingWindow: bool);
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn newWindow();
        /**
         * This is calling the `go()` method from the History Web API.
         * @param delta Position in history to move to relative to the current page,
         * where a negative value moves backwards, and positive forwards
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn goHistory(delta: f64);
        /**
         * Force the client to download the file in dataUrl with filename as file name
         * @param filename the name of the file to download
         * @param dataUrl the dataUrl of the file to download
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn downloadFile(filename: &str, dataUrl: &str);
        /**
         * Triggers the browser's native file upload dialog/popup
         * @param accept the file types to accept
         * @param capture the capture mode for the file input
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn uploadFile(accept: Option<String>, capture: Option<String>) -> JsValue;
        /**
         * Shows a flash notification to the user (top right corner)
         * @param message the message to show
         * @param type the type of notification to show
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn flashNotification(message: &str, typ: &str);
        /**
         * Exposes a filter box UI (similar to the page navigator and command palette)
         * @param label the label to show left of the input box
         * @param options the options to show and to filter on
         * @param helpText the help text to show below the input box
         * @param placeHolder the placeholder text to show in the input box
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn filterBox(label: &str, options: &[JsValue], helpText: &str, placeHolder: &str);
        /**
         * Shows a panel in the editor
         * @param id the location of the panel to show
         * @param mode the mode or "size" of the panel (unknown constraints; assume u64)
         * @param html the html content of the panel
         * @param script the script content of the panel
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn showPanel(id: &str, mode: f64, html: JsValue, script: &str);
        /**
         * Hides a panel in the editor
         * @param id the location of the panel to hide
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn hidePanel(id: &str);
        /**
         * Returns focus to the main editor.
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn focus();
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn showProgress(progressPercentage: Option<f64>, progressType: Option<String>);
        /**
         * Insert text at the specified position into the editor
         * @param text the text to insert
         * @param pos
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn insertAtPos(text: &str, pos: f64);
        /**
         * Replace the text in the specified range in the editor
         * @param from the start position of the range
         * @param to the end position of the range
         * @param text the text to replace with
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn replaceRange(from: f64, to: f64, text: &str);
        /**
         * Move the cursor to the specified position in the editor
         * @param pos the position to move the cursor to
         * @param center whether to center the cursor in the editor after moving
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveCursor(pos: f64, center: bool);
        /**
         * Move the cursor to the specified line and column in the editor
         * @param line the line number to move the cursor to
         * @param column the column number to move the cursor to
         * @param center whether to center the cursor in the editor after moving
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn moveCursorToLine(line: f64, column: f64, center: bool);
        /**
         * Insert text at the cursor position in the editor
         * @param text the text to insert
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn insertAtCursor(text: &str, scrollIntoView: bool, cursorPlaceHolder: bool);
        /**
         * Dispatch a CodeMirror transaction: https://codemirror.net/docs/ref/#state.Transaction
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn dispatch(change: JsValue);
        /**
         * Prompt the user for text input
         * @param message the message to show in the prompt
         * @param defaultValue a default value pre-filled in the prompt
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn prompt(message: &str, defaultValue: &str) -> Option<String>;
        /**
         * Prompt the user for confirmation
         * @param message the message to show in the confirmation dialog
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn confirm(message: &str) -> bool;
        /**
         * Corresponds to system alert. Displays a dialog box the user has
         * to dismiss.
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn alert(message: &str) -> bool;
        /**
         * Get the value of a UI option
         * @param key the key of the UI option to get
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn getUiOption(key: &str) -> Option<JsValue>;
        /**
         * Set the value of a UI option
         * @param key the key of the UI option to set
         * @param value the value to set the UI option to
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn setUiOption(key: &str, value: JsValue);
        /**
         * Perform a fold at the current cursor position
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn fold();
        /**
         * Perform an unfold at the current cursor position
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn unfold();
        /**
         * Toggle the fold at the current cursor position
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn toggleFold();
        /**
         * Fold all code blocks in the editor
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn foldAll();
        /**
         * Unfold all code blocks in the editor
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn unfoldAll();
        /**
         * Perform an undo operation of the last edit in the editor
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn undo();
        /**
         * Perform a redo operation of the last undo in the editor
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn redo();
        /**
         * Open the editor's native search panel
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn openSearchPanel();
        /**
         * Copy the specified data to the clipboard
         * @param data the data to copy
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn copyToClipboard(data: JsValue);
        /**
         * Delete the current line in the editor
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn deleteLine();
        /**
         * Select the entire document
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn selectAll();
        /**
         * Increase indentation of the current line or selection
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn indentMore();
        /**
         * Decrease indentation of the current line or selection
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn indentLess();
        /**
         * Comment or uncomment the current line in the editor
         */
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

        /**
         * Execute a Vim ex command
         * @param exCommand the ex command to execute
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn vimEx(exCommand: &str) -> JsValue;
        /**
         * Execute a vim config using the CodeMirror Vim Mode API
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn configureVimMode() -> JsValue;

        // Document editor specific syscalls

        /**
         * Send a message - or event if you will - to the currently used document editor
         * @param type the message type, which can be listend to
         * @param data data attached to the message
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn sendMessage(typ: &str, data: Option<JsValue>);
        /**
         * Check if the editor is running on a mobile device
         */
        #[wasm_bindgen(js_namespace = "editor")]
        pub async fn isMobile() -> bool;
    }
}

/// Returns the name of the page or document currently open in the editor.
pub async fn get_current_page() -> String {
    imported::getCurrentPage().await
}

/// Returns the meta data of the page or document currently open in the editor.
pub async fn get_current_page_meta() -> SBPlugapiInternalResult<Option<PageMeta>> {
    let opt_jv = imported::getCurrentPageMeta().await;
    if let Some(jv) = opt_jv {
        let page_meta: PageMeta = jv.try_into()?;

        Ok(Some(page_meta))
    } else {
        Ok(None)
    }
}

/// Returns the path of the page or document currently open in the editor.
pub async fn get_current_path() -> SBPlugapiInternalResult<SBPath> {
    let s = imported::getCurrentPath().await;

    let sbpath = SBPath::create(&s).ok_or(SilverBulletSysCallsError::SBPathCreateError)?;

    Ok(sbpath)
}

pub async fn get_recently_opened_pages() -> SBPlugapiInternalResult<Vec<PageMeta>> {
    let page_metas = imported::getRecentlyOpenedPages()
        .await
        .into_iter()
        .map(|v| TryInto::<PageMeta>::try_into(v))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(page_metas)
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
pub async fn get_cursor() -> SBPlugapiInternalResult<u64> {
    let pos = try_convert_f64_to_u64(imported::getCursor().await)
        .ok_or(internal_value_convert_error::<u64>())?;

    Ok(pos)
}

pub async fn get_selection() -> SBPlugapiInternalResult<Selection> {
    let object = imported::getSelection().await;

    let result = object.try_into()?;

    Ok(result)
}

pub async fn flash_notification(message: &str, typ: NotificationType) {
    let notif_type_name = Into::<&'static str>::into(typ).to_lowercase();

    imported::flashNotification(message, &notif_type_name).await
}
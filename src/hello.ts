import { editor } from "@silverbulletmd/silverbullet/syscalls";

import wasmAsUtf8Array from "../hello-wasm/pkg/wasm_bytes.js";
import {
  initSync,
  greet,
  make_note_link_absolute,
  copy_current_page_url,
  open_mainnote_archived,
  open_mainnote,
  open_subnote_archived,
  open_subnote,
} from "../hello-wasm/pkg/hello_wasm.js";

export async function ts_open_subnote() {
  initSync({ module: wasmAsUtf8Array });
  await open_subnote();
}

export async function ts_open_subnote_archived() {
  initSync({ module: wasmAsUtf8Array });
  await open_subnote_archived();
}

export async function ts_open_mainnote() {
  initSync({ module: wasmAsUtf8Array });
  await open_mainnote();
}

export async function ts_open_mainnote_archived() {
  initSync({ module: wasmAsUtf8Array });
  await open_mainnote_archived();
}

export async function ts_copy_current_page_url() {
  initSync({ module: wasmAsUtf8Array });
  await copy_current_page_url();
}

export async function ts_make_note_link_absolute() {
  initSync({ module: wasmAsUtf8Array });
  await make_note_link_absolute();
}

export async function helloWorld() {
  // await editor.flashNotification("(0) Command: helloWorld");
  // console.log("(1) Command: helloWorld");

  initSync({ module: wasmAsUtf8Array });
  await greet();
}

// From https://www.webdevtutor.net/blog/typescript-get-week-number
function get_week_number(date: Date): number {
  const firstDayOfYear = new Date(date.getFullYear(), 0, 1);
  // 1000 ms/s * 60 s/min * 60 min/h * 24 h/day = 86400000 ms/day
  const pastDaysOfYear = (date.getTime() - firstDayOfYear.getTime()) / 86400000;
  return Math.ceil((pastDaysOfYear + firstDayOfYear.getDay() + 1) / 7);
}

/// date +%Y-%m-%d\ Wk\ %V\ %a\ -\ %R\ %:z
function get_datetime_string_in_clusterline_format(date: Date): string {
  let year = date.getFullYear();
  let month = `${(date.getMonth() + 1).toString().padStart(2, "0")}`;
  let week = get_week_number(date);
  let day = `${date.getDate().toString().padStart(2, "0")}`;
  let day_name = (() => {
    let day = date.getDay();

    if (day == 1) {
      return "Mon";
    } else if (day == 2) {
      return "Tue";
    } else if (day == 3) {
      return "Wed";
    } else if (day == 4) {
      return "Thu";
    } else if (day == 5) {
      return "Fri";
    } else if (day == 6) {
      return "Sat";
    } else {
      return "Sun";
    }
  })();
  let hours = `${date.getHours().toString().padStart(2, "0")}`;
  let minutes = `${date.getMinutes().toString().padStart(2, "0")}`;
  let timezone_offset = date.getTimezoneOffset();
  let timezone_offset_abs = Math.abs(timezone_offset);
  let timezone_hh = (() => {
    let timezone_hh = timezone_offset_abs / 60;

    // We want how much ahead we are of UTC, so Us - UTC, not UTC - us.
    if (timezone_offset < 0) {
      return `+${timezone_hh.toString().padStart(2, "0")}`;
    } else {
      return `-${timezone_hh.toString().padStart(2, "0")}`;
    }
  })();
  let timezone_mm = `${(timezone_offset_abs % 60).toString().padStart(2, "0")}`;

  return `${year}-${month}-${day} Wk ${week} ${day_name} - ${hours}:${minutes} ${timezone_hh}:${timezone_mm}`;
}

export async function insert_timestamp() {
  await editor.insertAtCursor(
    get_datetime_string_in_clusterline_format(new Date()),
  );
}

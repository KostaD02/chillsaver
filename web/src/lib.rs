// * the browser front end: plain exported functions that main.js calls, so no bindings generator is needed
use chillsaver_core::{App, Key, Now};
use std::sync::Mutex;

static APP: Mutex<Option<App>> = Mutex::new(None);
// * the page writes text here, then calls set(length) or restore(length)
static SCRATCH: Mutex<[u8; 4096]> = Mutex::new([0; 4096]);
// * the last answer of settings(), for the page to read
static SETTINGS: Mutex<String> = Mutex::new(String::new());

fn scratch(length: u32) -> String {
    let bytes = SCRATCH.lock().unwrap();
    String::from_utf8_lossy(&bytes[..(length as usize).min(bytes.len())]).into_owned()
}

fn with<R>(action: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.lock().ok()?.as_mut().map(action)
}

// * `touch` lays the controls out as buttons; `fullscreen` says whether the page can fill the screen
#[unsafe(no_mangle)]
pub extern "C" fn init(width: i32, height: i32, touch: i32, fullscreen: i32) {
    let mut app = App::new(width, height);
    app.extra_help = if fullscreen != 0 { "f fullscreen" } else { "" };
    app.touch = touch != 0;
    *APP.lock().unwrap() = Some(app);
}

// * the local wall clock: hours 0-24, month 1-12, and a seed for the weather
#[unsafe(no_mangle)]
pub extern "C" fn sync(hour: f64, month: u32, seed: u32) {
    with(|app| app.sync(Now { hour, month, seed }));
}

// * a click or tap on a cell of the frame; returns the code of the key it pressed in the controls, or 0
#[unsafe(no_mangle)]
pub extern "C" fn click(x: i32, y: i32) -> u32 {
    with(|app| app.click(x, y)).flatten().map_or(0, Key::code)
}

#[unsafe(no_mangle)]
pub extern "C" fn resize(width: i32, height: i32) {
    with(|app| app.resize(width, height));
}

#[unsafe(no_mangle)]
pub extern "C" fn tick(elapsed: f32) -> *const u8 {
    with(|app| {
        app.tick(elapsed);
        app.frame.as_bytes().as_ptr()
    })
    .unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn set_pixel_base(width: i32, height: i32) {
    with(|app| app.pixel_base = Some((width, height)));
}

// * empty cells around the controls: columns at each side, rows above and below
#[unsafe(no_mangle)]
pub extern "C" fn set_padding(columns: i32, rows: i32) {
    with(|app| app.padding = (columns.clamp(0, 8), rows.clamp(0, 8)));
}

#[unsafe(no_mangle)]
pub extern "C" fn pixels_pointer() -> *const u8 {
    with(|app| app.canvas.as_bytes().as_ptr()).unwrap_or(std::ptr::null())
}

#[unsafe(no_mangle)]
pub extern "C" fn pixels_width() -> i32 {
    with(|app| app.canvas.width).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn pixels_height() -> i32 {
    with(|app| app.canvas.height).unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn scale() -> i32 {
    with(|app| app.scale).unwrap_or(1)
}

#[unsafe(no_mangle)]
pub extern "C" fn scratch_pointer() -> *mut u8 {
    SCRATCH.lock().unwrap().as_mut_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn set(length: u32) -> i32 {
    let text = scratch(length);
    let Some((key, value)) = text.split_once('=') else {
        return 0;
    };
    with(|app| app.set(key, value).is_ok() as i32).unwrap_or(0)
}

// * what there is to keep for the next visit: writes it down and returns its length; settings_pointer says where
#[unsafe(no_mangle)]
pub extern "C" fn settings() -> u32 {
    let text = with(|app| app.settings()).unwrap_or_default();
    let length = text.len() as u32;
    *SETTINGS.lock().unwrap() = text;
    length
}

#[unsafe(no_mangle)]
pub extern "C" fn settings_pointer() -> *const u8 {
    SETTINGS.lock().unwrap().as_ptr()
}

// * takes back what settings() gave on an earlier visit, written to the scratch
#[unsafe(no_mangle)]
pub extern "C" fn restore(length: u32) {
    let text = scratch(length);
    with(|app| app.restore(&text));
}

#[unsafe(no_mangle)]
pub extern "C" fn key(code: u32) {
    if let Some(key) = Key::from_code(code) {
        with(|app| app.key(key));
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn glyph(code: u32) -> u32 {
    chillsaver_core::glyph_char(code as u8) as u32
}

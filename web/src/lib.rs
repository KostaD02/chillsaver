// * the browser front end: plain exported functions that main.js calls, so no bindings generator is needed
use chillsaver_core::{App, Key, Now};
use std::sync::Mutex;

static APP: Mutex<Option<App>> = Mutex::new(None);
// * the page writes "key=value" here, then calls set(length)
static SCRATCH: Mutex<[u8; 256]> = Mutex::new([0; 256]);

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
    let bytes = *SCRATCH.lock().unwrap();
    let text = String::from_utf8_lossy(&bytes[..(length as usize).min(bytes.len())]);
    let Some((key, value)) = text.split_once('=') else {
        return 0;
    };
    with(|app| app.set(key, value).is_ok() as i32).unwrap_or(0)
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

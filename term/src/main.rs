// * the terminal front end: reads keys and the clock, and writes each frame as colored half blocks
use chillsaver_core::{App, Cell, Frame, Key, Now, Rgb, glyph_char};
use chrono::{Datelike, Local, Timelike};
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, MouseEventKind,
};
use crossterm::{cursor, execute, terminal};
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use std::{env, fs};

const HELP: &str = "chillsaver - animated pixel-art screensaver

USAGE: chillsaver [options]

  --scene <name|n>    start scene, by name or number (see --list)
  --weather <name>    clear, cloudy, rain, storm, snow, fog (turns auto off)
  --time <HH:MM>      custom time of day (default: live, the real local time)
  --speed <n>         simulated seconds per real second (default 1)
  --set <key=value>   any setting, repeatable; scene options too, e.g.
                      --set company=solaire --set hide=crow --set bonfire=low
  --list              print every scene with its objects and options
  --fps <n>           frames per second (default 30)
  --manual            do not rotate weather and scenes automatically
  --reset             forget what was kept from the last run and start fresh
  --saver             exit on any key
  --256               force 256-color output
  --truecolor         force 24-bit color output

SETTINGS for --set
  scene, weather, season, time (HH:MM or live), speed, scale (1-6),
  live, ascii, auto, paused, hud (on/off),
  hide and show (object names, comma separated), and the options of a scene

KEYS
  left/right n/p  scene        1-9  toggle object   0  show all
  w / W           weather      up/down  time +/-15 min; hold for 30, then 60
  l               live: the time of day follows your real clock (or click LIVE)
  a               auto: the weather changes by itself every 5-10 min to suit the
                  season, and the scene after every 4th change (w turns it off)
  space           pause time   + -  speed           h  pin hud
  m               ascii mode   z x  scale down/up
  c v b g j k u i o  cycle the options of a scene (shift goes back)
  q / esc         quit

What you change is kept for the next run, the options above still win over it.";

struct Options {
    sets: Vec<(String, String)>,
    list: bool,
    reset: bool,
    fps: f32,
    saver: bool,
    truecolor: bool,
}

fn parse_arguments() -> Result<Options, String> {
    let mut options = Options {
        sets: Vec::new(),
        list: false,
        reset: false,
        fps: 30.0,
        saver: false,
        truecolor: detect_truecolor(),
    };
    let mut arguments = env::args().skip(1);
    while let Some(argument) = arguments.next() {
        let mut next_value = || arguments.next().ok_or(format!("{argument} needs a value"));
        match argument.as_str() {
            "-h" | "--help" => return Err(HELP.into()),
            "--scene" | "--weather" | "--time" | "--speed" => {
                options.sets.push((argument[2..].to_string(), next_value()?))
            }
            "--set" => {
                let pair = next_value()?;
                let (key, value) = pair
                    .split_once('=')
                    .ok_or(format!("--set needs key=value, got {pair}"))?;
                options.sets.push((key.to_string(), value.to_string()));
            }
            "--list" => options.list = true,
            "--reset" => options.reset = true,
            "--fps" => options.fps = next_value()?.parse::<f32>().map_err(|_| "bad --fps")?.clamp(1.0, 120.0),
            "--manual" => options.sets.push(("auto".to_string(), "off".to_string())),
            "--saver" => options.saver = true,
            "--256" => options.truecolor = false,
            "--truecolor" => options.truecolor = true,
            _ => return Err(format!("unknown option: {argument}\n\n{HELP}")),
        }
    }
    // object names belong to a scene, so the scene is set first
    options.sets.sort_by_key(|(key, _)| key != "scene");
    Ok(options)
}

fn detect_truecolor() -> bool {
    let variable = |name: &str| env::var(name).unwrap_or_default();
    cfg!(windows)
        || matches!(variable("COLORTERM").as_str(), "truecolor" | "24bit")
        || matches!(variable("TERM_PROGRAM").as_str(), "iTerm.app" | "WezTerm" | "vscode")
        || !variable("WT_SESSION").is_empty()
}

struct Restore;

impl Drop for Restore {
    fn drop(&mut self) {
        let _ = execute!(
            io::stdout(),
            DisableMouseCapture,
            terminal::EnableLineWrap,
            cursor::Show,
            terminal::LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
    }
}

fn main() {
    let options = match parse_arguments() {
        Ok(options) => options,
        Err(message) => {
            println!("{message}");
            std::process::exit(if message == HELP { 0 } else { 2 });
        }
    };
    if let Err(error) = run(options) {
        eprintln!("chillsaver: {error}");
        std::process::exit(1);
    }
}

// * what was chosen, kept in a file between runs; a file that cannot be read or written is done without
struct Keep {
    file: Option<PathBuf>,
    kept: String,
}

impl Keep {
    // * %APPDATA%\chillsaver\settings.txt on Windows, ~/.config/chillsaver/settings.txt elsewhere
    fn open(reset: bool) -> Keep {
        let folder = if cfg!(windows) {
            env::var_os("APPDATA").map(PathBuf::from)
        } else {
            env::var_os("XDG_CONFIG_HOME")
                .filter(|folder| !folder.is_empty())
                .map(PathBuf::from)
                .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        };
        let file = folder.map(|folder| folder.join("chillsaver").join("settings.txt"));
        if reset && let Some(file) = &file {
            _ = fs::remove_file(file);
        }
        let kept = file
            .as_ref()
            .and_then(|file| fs::read_to_string(file).ok())
            .unwrap_or_default();
        Keep { file, kept }
    }

    // * writes the file when something changed since it was last read or written
    fn save(&mut self, app: &App) {
        let text = app.settings();
        if text == self.kept {
            return;
        }
        if let Some(file) = &self.file {
            _ = file.parent().map(fs::create_dir_all);
            _ = fs::write(file, &text);
        }
        self.kept = text;
    }
}

fn wall_clock(seed: u32) -> Now {
    let now = Local::now();
    Now {
        hour: now.num_seconds_from_midnight() as f64 / 3600.0,
        month: now.month(),
        seed,
    }
}

fn run(options: Options) -> io::Result<()> {
    let mut app = App::new(1, 1);
    let seed = std::time::UNIX_EPOCH
        .elapsed()
        .map_or(0, |elapsed| elapsed.as_secs() as u32);
    app.sync(wall_clock(seed));
    // what was kept comes back first, then the options have the last word
    let mut keep = Keep::open(options.reset);
    app.restore(&keep.kept);
    for (key, value) in &options.sets {
        app.set(key, value).map_err(io::Error::other)?;
    }
    if options.list {
        print!("{}", app.describe());
        return Ok(());
    }

    let (width, height) = terminal::size()?;
    app.resize(width as i32, height as i32);
    terminal::enable_raw_mode()?;
    let _restore = Restore;
    let mut out = io::stdout();
    execute!(
        out,
        terminal::EnterAlternateScreen,
        terminal::DisableLineWrap,
        EnableMouseCapture,
        cursor::Hide
    )?;

    let frame_time = Duration::from_secs_f32(1.0 / options.fps);
    let mut previous: Vec<Cell> = Vec::new();
    let mut buffer = Vec::with_capacity(1 << 16);
    let mut last = Instant::now();
    // * when the next frame is due; it moves on by a whole frame each time, so a wait that overran is made up
    let mut due = last;
    let mut saved = last;
    'frames: loop {
        let now = Instant::now();
        if now - saved >= Duration::from_secs(1) {
            keep.save(&app);
            saved = now;
        }
        app.sync(wall_clock(seed));
        app.tick((now - last).as_secs_f32().min(0.25));
        last = now;
        paint(&mut buffer, app.terminal_frame(), &mut previous, options.truecolor);
        if !buffer.is_empty() {
            // ? a terminal that knows these two marks shows the frame all at once; the others ignore them
            out.write_all(b"\x1b[?2026h")?;
            out.write_all(&buffer)?;
            out.write_all(b"\x1b[?2026l")?;
            out.flush()?;
        }

        // after a stall the missed frames are dropped
        due = (due + frame_time).max(now);
        while event::poll(due.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key_event) if key_event.kind != KeyEventKind::Release => {
                    let ctrl_c =
                        key_event.code == KeyCode::Char('c') && key_event.modifiers.contains(KeyModifiers::CONTROL);
                    if options.saver || ctrl_c || matches!(key_event.code, KeyCode::Char('q') | KeyCode::Esc) {
                        break 'frames;
                    }
                    let key = match key_event.code {
                        KeyCode::Left => Some(Key::Left),
                        KeyCode::Right => Some(Key::Right),
                        KeyCode::Up => Some(Key::Up),
                        KeyCode::Down => Some(Key::Down),
                        KeyCode::Char(character) => Some(Key::Char(character)),
                        _ => None,
                    };
                    if let Some(key) = key {
                        app.key(key);
                    }
                }
                Event::Mouse(mouse) if matches!(mouse.kind, MouseEventKind::Down(_)) => {
                    // everything in the controls can be clicked, "q quit" included
                    if app.click(mouse.column as i32, mouse.row as i32) == Some(Key::Char('q')) {
                        break 'frames;
                    }
                }
                Event::Resize(width, height) => {
                    app.resize(width as i32, height as i32);
                    previous.clear();
                }
                _ => {}
            }
        }
    }
    keep.save(&app);
    Ok(())
}

// * only cells that changed since the last frame are sent
fn paint(buffer: &mut Vec<u8>, frame: &Frame, previous: &mut Vec<Cell>, truecolor: bool) {
    buffer.clear();
    let full = previous.len() != frame.cells.len();
    if full {
        previous.clone_from(&frame.cells);
        buffer.extend_from_slice(b"\x1b[0m\x1b[2J");
    }
    let (mut foreground, mut background) = (None, None);
    let mut at = None;
    for y in 0..frame.height {
        for x in 0..frame.width {
            let i = (y * frame.width + x) as usize;
            let cell = frame.cells[i];
            if !full && previous[i] == cell {
                continue;
            }
            previous[i] = cell;
            if at != Some((x, y)) {
                let _ = write!(buffer, "\x1b[{};{}H", y + 1, x + 1);
            }
            if cell.glyph != b' ' && foreground != Some(cell.foreground) {
                set_color(buffer, 38, cell.foreground, truecolor);
                foreground = Some(cell.foreground);
            }
            if background != Some(cell.background) {
                set_color(buffer, 48, cell.background, truecolor);
                background = Some(cell.background);
            }
            let mut utf8 = [0u8; 4];
            buffer.extend_from_slice(glyph_char(cell.glyph).encode_utf8(&mut utf8).as_bytes());
            at = Some((x + 1, y));
        }
    }
}

fn set_color(buffer: &mut Vec<u8>, layer: u8, color: Rgb, truecolor: bool) {
    let _ = if truecolor {
        write!(buffer, "\x1b[{layer};2;{};{};{}m", color.0, color.1, color.2)
    } else {
        write!(buffer, "\x1b[{layer};5;{}m", ansi256(color))
    };
}

fn ansi256(color: Rgb) -> u8 {
    let (low, high) = (color.0.min(color.1).min(color.2), color.0.max(color.1).max(color.2));
    if high - low < 10 {
        let luma = color.luma() as u8;
        return match luma {
            0..8 => 16,
            239.. => 231,
            _ => 232 + (luma - 8) / 10,
        };
    }
    let level = |channel: u8| {
        if channel < 48 {
            0
        } else if channel < 115 {
            1
        } else {
            (channel - 35) / 40
        }
    };
    16 + 36 * level(color.0) + 6 * level(color.1) + level(color.2)
}

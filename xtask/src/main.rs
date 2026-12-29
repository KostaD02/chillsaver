// * chores that would otherwise need a shell script: `cargo web` and `cargo pictures` (see .cargo/config.toml)
use chillsaver_core::{App, Key, Now};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

fn main() -> io::Result<()> {
    match env::args().nth(1).as_deref() {
        Some("web") => web(),
        Some("pictures") => {
            pictures();
            Ok(())
        }
        _ => {
            eprintln!("usage: cargo web | cargo pictures");
            std::process::exit(2);
        }
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

// * the page and the wasm it loads, side by side in dist/, so any static host can serve the folder
fn web() -> io::Result<()> {
    const TARGET: &str = "wasm32-unknown-unknown";
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .current_dir(root())
        .args(["build", "-p", "chillsaver-web", "--release", "--target", TARGET])
        .status()?;
    if !built.success() {
        return Err(io::Error::other(format!(
            "the build failed; is the target installed? rustup target add {TARGET}"
        )));
    }
    let dist = root().join("dist");
    fs::create_dir_all(&dist)?;
    let target = env::var("CARGO_TARGET_DIR").map_or(root().join("target"), PathBuf::from);
    let files = [
        root().join("web/index.html"),
        root().join("web/main.js"),
        // the picture shown when the page is shared, the same one the README opens with
        root().join("docs/old-town.png"),
        root().join("web/favicon.ico"),
        target.join(TARGET).join("release/chillsaver_web.wasm"),
    ];
    for file in files {
        fs::copy(&file, dist.join(file.file_name().unwrap()))?;
    }
    println!("dist/ is ready: serve it with any static server, e.g. python -m http.server -d dist");
    Ok(())
}

// * one line per case: a hash of every pixel and cell of a few dozen frames; the same picture gives the same lines
// ? the numbers hold for one machine: another math library may round a sine differently
fn pictures() {
    let sizes = [
        ("web", 160, 45, Some((640, 360))),
        ("webwide", 240, 60, Some((960, 480))),
        ("term", 160, 45, None),
        ("small", 80, 24, None),
        ("tiny", 30, 10, None),
    ];
    let looks: [&[(&str, &str)]; 6] = [
        &[("weather", "clear"), ("time", "13:00")],
        &[("weather", "storm"), ("time", "22:00")],
        &[("weather", "snow"), ("time", "08:00"), ("season", "winter")],
        &[("weather", "rain"), ("time", "18:30")],
        &[("weather", "fog"), ("time", "05:40"), ("scale", "2")],
        &[("weather", "cloudy"), ("time", "00:30"), ("ascii", "on"), ("hud", "on")],
    ];
    let scenes = App::new(1, 1).scene_names();
    for (scene, title) in scenes.iter().enumerate() {
        for (name, width, height, base) in sizes {
            for (i, look) in looks.iter().enumerate() {
                let mut app = App::new(width, height);
                app.pixel_base = base;
                app.sync(Now {
                    hour: 13.0,
                    month: 6,
                    seed: 7,
                });
                app.set("scene", &(scene + 1).to_string()).unwrap();
                for (key, value) in *look {
                    app.set(key, value).unwrap();
                }
                let mut hash = 0xcbf2_9ce4_8422_2325u64;
                let mut eat = |bytes: &[u8]| {
                    for &byte in bytes {
                        hash = (hash ^ byte as u64).wrapping_mul(0x100_0000_01b3);
                    }
                };
                // short steps and long ones, with objects switched off and on and a resize in the middle
                let steps = [
                    0.033f32, 0.033, 0.016, 0.25, 0.033, 0.1, 0.25, 0.25, 0.033, 0.016, 0.033, 0.2,
                ];
                for (step, elapsed) in steps.into_iter().enumerate() {
                    match step {
                        5 => app.key(Key::Char('5')),
                        7 => {
                            app.key(Key::Char('5'));
                            app.key(Key::Up);
                        }
                        9 => app.resize(width + 3, height + 1),
                        _ => {}
                    }
                    app.tick(elapsed);
                    eat(app.canvas.as_bytes());
                    eat(app.terminal_frame().as_bytes());
                }
                // and much later, where the slow movements are somewhere else
                for _ in 0..3 {
                    for _ in 0..97 {
                        app.tick(0.25);
                    }
                    eat(app.canvas.as_bytes());
                    eat(app.terminal_frame().as_bytes());
                }
                println!("{title} / {name} / {i}: {hash:016x}");
            }
        }
    }
}

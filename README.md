<h1 align="center">Chillsaver</h1>

<p align="center">
  <img src="./docs/old-town.png" alt="chillsaver-old-town-scene" width="720px"/>
  <br>
  <em>animated pixel-art screensaver for the terminal and the browser.</em>
</p>

<p align="center">
  <a href="CONTRIBUTING.md">Contributing Guidelines</a>
  ·
  <a href="https://github.com/KostaD02/chillsaver/issues">Submit an Issue</a>
  ·
  <a href="https://kostad02.github.io/chillsaver/">Live demo</a>
  <br>
</p>

<p align="center">
  <a href="https://github.com/KostaD02/chillsaver/actions/workflows/ci.yml"><img src="https://github.com/KostaD02/chillsaver/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
</p>

<h2>Table of contents</h2>

- [Introduction](#introduction)
- [Features](#features)
- [Preview](#preview)
- [Getting started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Terminal](#terminal)
  - [Browser](#browser)
- [Usage](#usage)
  - [Keys](#keys)
  - [Touch](#touch)
  - [Settings](#settings)
  - [Scenes](#scenes)
- [How does it work](#how-does-it-work)
- [Development](#development)
- [Project architecture](#project-architecture)
- [Contributing](#contributing)
- [Issues](#issues)
- [License](#license)

## Introduction

Chillsaver is an animated pixel-art screensaver that runs in the terminal and in the browser.
Every scene is painted by code, frame by frame, there are no image files.
The time of day, the season and the weather change the picture, so it never looks the same twice.

Leave it on a second monitor, in a terminal tab or on an old tablet and chill.

## Features

- **Five scenes** - Firelink Shrine, Lake, Mountain, Old Town and Forest
- **Time of day** - sunrise, noon, sunset and night with stars, it can follow your real clock
- **Weather** - clear, cloudy, rain, storm, snow and fog, it can change by itself to suit the season
- **Seasons** - picked from the current month, or set by hand
- **Living scenes** - people, animals, fire, wind, water with reflections and windows that light up in the evening
- **Customizable** - hide or show any object of a scene and switch its options
- **Remembers** - what you change is kept for the next time, in the browser and in the terminal
- **Terminal and browser** - the same engine draws both
- **Touch support** - on a phone or tablet the controls show up as buttons, swipe to change the scene
- **Text mode** - draw the scene with ASCII characters
- **Small** - the engine has no dependencies and the web version is about 300 KB compressed

## Preview

![Old Town](./docs/old-town.png)

<details>
<summary><strong>More scenes</strong></summary>
<br>

|           Lake           |             Mountain             |
| :----------------------: | :------------------------------: |
| ![Lake](./docs/lake.png) | ![Mountain](./docs/mountain.png) |

|            Forest            |                Firelink Shrine                 |
| :--------------------------: | :--------------------------------------------: |
| ![Forest](./docs/forest.png) | ![Firelink Shrine](./docs/firelink-shrine.png) |

|                Old Town at night                |
| :---------------------------------------------: |
| ![Old Town at night](./docs/old-town-night.png) |

</details>

## Getting started

See instructions to run Chillsaver below.

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.88 or newer

That's all you need to run it.
For local development check the [Development](#development) section.

### Terminal

```
git clone https://github.com/KostaD02/chillsaver
cd chillsaver
cargo run --release -p chillsaver
```

> [!TIP]
> Use a terminal with true color support and make the font smaller, more cells means a more detailed picture.

### Browser

The latest version is live at [kostad02.github.io/chillsaver](https://kostad02.github.io/chillsaver/).

The built page is also on npm as [`@kostad/chillsaver`](https://www.npmjs.com/package/@kostad/chillsaver), ready to be hosted:

```
npm install @kostad/chillsaver
```

To build the page yourself:

```
cargo web
```

Either way, the `dist/` folder is the whole site.
Serve it with any static server, for example:

```
python -m http.server -d dist
```

Then open [http://localhost:8000](http://localhost:8000).

> [!NOTE]
> Opening `dist/index.html` directly from the disk will not work, browsers load WebAssembly only over `http(s)`.

## Usage

### Keys

| Key                     | What it does                                            |
| ----------------------- | ------------------------------------------------------- |
| left / right, `n` / `p` | next or previous scene                                  |
| `1`-`9`, `0`            | hide or show an object of the scene, `0` shows all      |
| `c` `v` `b` `g`         | cycle the options of the scene (shift goes back)        |
| `w`                     | weather                                                 |
| up / down               | time of day, 15 minutes at a time (hold to go faster)   |
| `l`                     | live (the time follows your real clock)                 |
| `a`                     | auto (the weather changes by itself to suit the season) |
| space, `+` / `-`        | pause, speed                                            |
| `z` / `x`               | scale the pixels down or up                             |
| `m`                     | text mode                                               |
| `h`                     | keep the controls on screen                             |
| `f`                     | full screen (browser)                                   |
| `q` or esc              | quit (terminal)                                         |

### Touch

On a phone or tablet there are no keys.
Tap the picture and the controls come up as buttons, tap the line of the day to set the hour and swipe sideways for the next or previous scene.

### Settings

Everything the keys do can also be set at the start.
In the terminal use flags:

```
cargo run --release -p chillsaver -- --scene lake --time 21:30 --weather clear --set angler=boat
```

In the browser use the address:

```
http://localhost:8000/?scene=lake&time=21:30&weather=clear&angler=boat
```

Available settings: `scene`, `weather` (clear, cloudy, rain, storm, snow, fog), `season`, `time` (`HH:MM` or `live`), `speed`, `scale`, `auto`, `hud`, `hide` and `show` (object names, comma separated), plus the options of the scene.

> [!TIP]
> `--list` prints every scene with its objects and options, `--help` prints the rest of the flags.

What you change is kept for the next start: the scene, hidden objects, options, weather and the rest.
The time of day is not kept, every start is at the real time. A speed you picked is kept and goes on from there.
The browser keeps it in local storage (`kd-chillsaver-settings`), the terminal in a small file (`%APPDATA%\chillsaver\settings.txt` on Windows, `~/.config/chillsaver/settings.txt` elsewhere).
Flags and the address still win over what was kept.

To start fresh use `--reset` in the terminal or add `?reset` to the address.

### Scenes

| Scene           | Objects                                                               | Options                             |
| --------------- | --------------------------------------------------------------------- | ----------------------------------- |
| Firelink Shrine | ruins, cliff, tree, grass, bonfire, people, crow, spire, plants       | `company`, `wind`, `bonfire`, `air` |
| Lake            | mountains, forest, cabin, pier, boat, people, campfire, birds, plants | `angler`, `wind`, `campfire`, `air` |
| Mountain        | range, peaks, clouds, ridge, camp, flags, people, animals, plants     | `wind`, `aurora`, `air`             |
| Old Town        | hills, houses, tower, bridge, boat, people, lamps, animals, plants    | `lights`, `wind`, `air`, `visitor`  |
| Forest          | woods, trees, canopy, stream, log, animals, lantern, mushrooms, ferns | `leaves`, `wind`, `air`, `lantern`  |

## How does it work

A scene is a small program that paints one frame on a canvas of pixels.
Nothing is stored as an image, everything is drawn from shapes, noise and a few numbers.

- Scenes are drawn in units instead of pixels, so the same scene fits a small terminal and a big screen.
- The still parts (mountains, houses, trees) are painted once and kept, only moving things are painted every frame.
- Light is applied on top: the hour and the weather tint the picture, fires and lamps add their own glow.
- Water reflections are computed from the picture above the waterline, there is no package behind it.
- In the terminal every cell shows two pixels with a half block character, in the browser the same picture goes to WebGL.

## Development

`pnpm` is used only for the git hooks, Prettier and commitlint, the project itself is plain Rust.

```
pnpm install
```

- `pnpm start` - run the terminal version
- `pnpm build` - build the web version into `dist/`
- `pnpm test` - run the tests
- `pnpm lint` - lint everything with Clippy
- `pnpm format` - format everything with rustfmt and Prettier
- `pnpm pictures` - print a fingerprint of every scene, to compare before and after a change

> [!TIP]
> `pnpm pictures` is for changes that must not alter the picture, like making something faster. The fingerprints differ from one computer to another, so compare runs made on the same one.

## Project architecture

The project is a Cargo workspace.

- `core` - the engine, it has no dependencies
  - `app` - settings, keys and the controls drawn on top of the scene
  - `kit` - reusable parts that scenes are built from (sky, light, water, fire, plants, houses, people, animals, weather)
  - `scenes` - one folder per scene
- `term` - terminal front end
- `web` - browser front end (WebAssembly and a small page that shows it)
- `xtask` - `cargo web` and `cargo pictures`

Want to add a scene? Check [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributing

Pull requests are welcome.
Please read the [CONTRIBUTING.md](CONTRIBUTING.md) guide before you start.

## Issues

Found a bug or have an idea for a new scene?
Feel free to open an [issue](https://github.com/KostaD02/chillsaver/issues).

## License

[MIT](LICENSE) © Konstantine Datunishvili

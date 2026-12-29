# Contributing

First of all, thanks for taking the time to contribute!

## How to start

First we need to clone the repository:

```
git clone https://github.com/KostaD02/chillsaver
```

Then install packages:

```
cd chillsaver
pnpm install
```

The project itself is written in [Rust](https://www.rust-lang.org/), `pnpm` is here only for the git hooks, Prettier and commitlint.
The Rust toolchain and the WebAssembly target are picked up from `rust-toolchain.toml`, so there is nothing else to install.

Start it in the terminal:

```
pnpm start
```

Or build the web version into `dist/`:

```
pnpm build
```

## Useful scripts

- `pnpm start` - run the terminal version
- `pnpm build` - build the web version into `dist/`
- `pnpm test` - run the tests
- `pnpm lint` - lint everything with Clippy
- `pnpm format` / `pnpm format:check` - format everything with rustfmt and Prettier
- `pnpm pictures` - print a fingerprint of every scene in many settings

The same things work with plain `cargo` as well: `cargo run --release -p chillsaver`, `cargo web`, `cargo pictures`.

## File structure

The project is a Cargo workspace.

- `core` - the engine, it has no dependencies
  - `app` - settings, keys and the controls drawn on top of the scene
  - `kit` - reusable parts that scenes are built from (sky, light, water, fire, plants, houses, people, animals, weather)
  - `scenes` - one folder per scene
- `term` - terminal front end
- `web` - browser front end (WebAssembly and a small page that shows it)
- `xtask` - `cargo web` and `cargo pictures`

## Adding a new scene

Every scene lives in its own folder inside `core/src/scenes` and implements the `Scene` trait.
Check `core/src/scenes/lake` for the pattern.

- Anything that could be useful for another scene goes to `core/src/kit`, the scene folder keeps only what is unique for that place.
- Register the scene in `all()` inside `core/src/scenes/mod.rs` and it will show up in both front ends.
- Add a picture of it to `docs/` and mention it in the README.

## Commits and pull requests

The project uses [conventional commits](https://www.conventionalcommits.org/), enforced by commitlint on every commit and on PR titles in CI.
PRs are squash merged, so the PR title becomes the commit on `main`.

Before pushing, make sure the following pass:

```
pnpm format:check
pnpm lint
pnpm test
```

CI runs format check, lint, tests and the web build on every PR.
Every PR also gets its own preview of the web version, the link is in the comment on the PR, and `main` is published to the [live demo](https://kostad02.github.io/chillsaver/).

## Keep in mind

- A scene must look the same after a refactor. Run `pnpm pictures` before and after the change and compare the output, it should be identical unless you changed the picture on purpose.
- Scenes are drawn in units, not in pixels, so the same scene works for a small terminal and for a big screen. Never hardcode pixel sizes.
- The still parts of a scene are painted once and reused, only moving things are painted every frame. Keep it that way, the terminal version should stay light.
- `core` has no dependencies, **let's keep it that way**.
- Names are full words, no abbreviations (`canvas`, not `cv`).
- Comments are short. `// *` says what the thing is, `// ?` explains why something is odd, `// TODO:` is for later.

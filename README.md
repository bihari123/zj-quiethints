# zj-quiethints

A fork of [Zellij](https://github.com/zellij-org/zellij)'s built-in `status-bar`
plugin. It behaves exactly like the default status bar, except the keyboard
**shortcut hints are hidden by default** and toggled on/off with a keybinding.

Based on Zellij **v0.44.3**.

## What was changed

Versus the upstream `status-bar` plugin:

1. A `hidden` flag (default **true**) — when hidden, the bar shows only a faint
   reminder label (see below) instead of the shortcut hints.
2. A `pipe()` handler: a `toggle_hints` pipe message flips `hidden`.
3. A one-time `request_permission(ReadApplicationState)` in `load()` (a
   file-loaded plugin isn't implicitly trusted like a built-in).

### Config (set in the layout's `plugin { … }` block)

| Key | Default | Meaning |
| --- | --- | --- |
| `start_hidden` | `true` | Start with the shortcut hints hidden. Set `"false"` to start shown. |
| `hint_label` | `Alt+h` | Faint reminder shown while hidden, so the toggle stays discoverable. Set to `""` for a fully blank bar. Change this if you bind the toggle to a different key. |

## Build

Requires a Rust toolchain and the `wasm32-wasip1` target.

```bash
./build.sh            # builds target/wasm32-wasip1/release/status-bar.wasm
./build.sh --install  # also copies it to ~/.config/zellij/plugins/status-bar.wasm
```

## Use it

1. Install the wasm (see above), or point at the prebuilt `status-bar.wasm`.
2. In your layout, replace the built-in `status-bar` with this file. Example
   `~/.config/zellij/layouts/default.kdl`:

   ```kdl
   layout {
       pane size=1 borderless=true {
           plugin location="tab-bar"
       }
       pane
       pane size=2 borderless=true {
           plugin location="file:~/.config/zellij/plugins/status-bar.wasm"
       }
   }
   ```

3. Add a keybind to toggle the hints (this example uses `Alt+h`) in
   `~/.config/zellij/config.kdl`, inside a `keybinds` block:

   ```kdl
   shared_except "locked" {
       bind "Alt h" {
           MessagePlugin "file:~/.config/zellij/plugins/status-bar.wasm" {
               name "toggle_hints"
           }
       }
   }
   ```

Start a **new** session. The bottom bar starts blank; press your toggle key to
show the shortcut hints, press again to hide. On first load Zellij asks to grant
the plugin permission — press `y` once.

## Version compatibility

Built against the `zellij-tile` / `zellij-tile-utils` `0.44.3` crates. If you
upgrade Zellij to a version with a different plugin ABI, bump those versions in
`Cargo.toml` (re-applying the changes above if upstream `status-bar` changed),
then rebuild.

## License

MIT. Derivative work of the Zellij `status-bar` plugin; see
[`LICENSE`](./LICENSE) for the original Zellij copyright and attribution.

# zj-quiethints

A fork of [Zellij](https://github.com/zellij-org/zellij)'s built-in `status-bar`
plugin. It behaves exactly like the default status bar, except the keyboard
**shortcut hints are hidden by default** — the bar shows only a faint reminder,
and you **click the bar to toggle** the hints on/off.

No keybinding or `config.kdl` change is required: the toggle is handled entirely
inside the plugin via a mouse click. (A `toggle_hints` pipe message is also
supported if you *do* want to drive it from a keybinding — see below.)

Based on Zellij **v0.44.3**.

## What was changed

Versus the upstream `status-bar` plugin:

1. A `hidden` flag (default **true**) — when hidden, the bar shows only a faint
   reminder label instead of the shortcut hints.
2. A **left-click** on the bar toggles `hidden` (subscribes to `Mouse` events).
3. A `pipe()` handler: a `toggle_hints` pipe message also flips `hidden`
   (optional, for driving it from a keybinding via `MessagePlugin`).
4. A one-time `request_permission(ReadApplicationState)` in `load()` (a
   file-loaded plugin isn't implicitly trusted like a built-in).

### Config (set in the layout's `plugin { … }` block)

| Key | Default | Meaning |
| --- | --- | --- |
| `start_hidden` | `true` | Start with the shortcut hints hidden. Set `"false"` to start shown. |
| `hint_label` | `click for keys` | Faint reminder shown while hidden, so the toggle stays discoverable. Set to `""` for a fully blank bar. |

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
       pane size=1 borderless=true {
           plugin location="file:~/.config/zellij/plugins/status-bar.wasm" {
               hint_label "click for keys"
           }
       }
   }
   ```

Start a **new** session. The bottom bar shows a faint reminder; **click it** to
reveal the shortcut hints, click again to hide. On first load Zellij asks to
grant the plugin permission — press `y` once. Mouse mode must be enabled
(it is by default).

### Optional: drive it from a keybinding instead of the mouse

If you prefer a key, add a **broadcast** `MessagePlugin` bind in `config.kdl`
(broadcast — no plugin location — so it pipes to the running bar instead of
launching a new pane):

```kdl
shared_except "locked" {
    bind "Alt h" {
        MessagePlugin {
            name "toggle_hints"
        }
    }
}
```

## Version compatibility

Built against the `zellij-tile` / `zellij-tile-utils` `0.44.3` crates. If you
upgrade Zellij to a version with a different plugin ABI, bump those versions in
`Cargo.toml` (re-applying the changes above if upstream `status-bar` changed),
then rebuild.

## License

MIT. Derivative work of the Zellij `status-bar` plugin; see
[`LICENSE`](./LICENSE) for the original Zellij copyright and attribution.

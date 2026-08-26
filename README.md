# zj-quiethints

A fork of [Zellij](https://github.com/zellij-org/zellij)'s built-in `status-bar`
plugin. It behaves like the default status bar — the keyboard **shortcut hints are
shown** — but the hints can be **hidden on demand**: set `start_hidden "true"`
to start collapsed, and bind a key to the `toggle_hints` pipe message to show or
hide them at any time (see below).

There is no mouse handling: the toggle is driven purely by the pipe message.

Based on Zellij **v0.44.3**.

## What was changed

Versus the upstream `status-bar` plugin:

1. A `hidden` flag (default **false**) — when hidden, the bar shows only a faint
   reminder label instead of the shortcut hints.
2. A `pipe()` handler: a `toggle_hints` pipe message flips `hidden`, so a
   keybinding can show/hide the hints via `MessagePlugin`.
3. A one-time `request_permission(ReadApplicationState)` in `load()` (a
   file-loaded plugin isn't implicitly trusted like a built-in).

### Config (set in the layout's `plugin { … }` block)

| Key | Default | Meaning |
| --- | --- | --- |
| `start_hidden` | `false` | Hints are shown by default. Set `"true"` to start with them hidden. |
| `hint_label` | `""` (empty) | Faint reminder shown *only* while hidden; empty renders a fully blank bar. Set it to name whatever key you bound. |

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
           plugin location="file:~/.config/zellij/plugins/status-bar.wasm"
       }
   }
   ```

Start a **new** session. The bottom bar shows the shortcut hints, same as the
built-in bar. On first load Zellij asks to grant the plugin permission — press
`y` once.

### Hiding the hints

To collapse the bar, bind a key to the `toggle_hints` pipe message. Use a
**broadcast** `MessagePlugin` bind in `config.kdl` (broadcast — no plugin
location — so it pipes to the running bar instead of launching a new pane):

```kdl
shared_except "locked" {
    bind "Alt ?" {
        MessagePlugin {
            name "toggle_hints"
        }
    }
}
```

Pick a key that is free in your config — note `Alt h` is bound to
`MoveFocusOrTab "left"` in the default keybindings. Pair it with `hint_label` if
you want a reminder while collapsed:

```kdl
plugin location="file:~/.config/zellij/plugins/status-bar.wasm" {
    start_hidden "true"
    hint_label "Alt+? for keys"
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

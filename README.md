# gpui-starter-template

A `cargo-generate` template providing starter projects for [GPUI](https://gpui.rs), Zed's GPU-accelerated UI framework for Rust.

Used by [`cargo-gpui`](https://github.com/Vanuan/cargo-gpui) — `cargo gpui new my-app` generates from this repo — but it works with plain `cargo-generate` too:

```bash
cargo generate --git https://github.com/Vanuan/gpui-starter-template
```

Either way, you'll be asked to pick a backend and a starter. The generated project contains only that starter.

## The starters

The three starters build on each other, each adding one or more of GPUI's layers — entity, view, and custom element.

### hello-world (~20 lines)

The minimal entity, window, and view.

`cx.new` hands ownership of `HelloWorld` to GPUI as an entity. `cx.open_window` creates the window and registers that entity as its root view. `Render` returns a tree of styled elements built with `div()` — this is the "view" layer.

### counter-immediate-box (~100 lines)

Adds a custom `Element` and a click handler.

`Square` implements `Element` directly rather than being built from `div()` — it draws its own outline with `PathBuilder` in `paint`. The click count is overlaid on top of it using `.absolute().inset_0()`, a pattern that comes up again in the ripple starter. `.cursor_pointer()` makes the box look clickable, `.on_click` wires up the handler, and `cx.notify()` tells GPUI to re-render after `clicks` changes.

### counter-immediate-ripple (~300 lines)

The full counter app. Builds on the previous starter by adding actions, keybindings, focus, and an animated custom element.

**Actions and keybindings** — input is dispatched through named actions rather than handled only at the element level:

```rust
actions!(app, [Quit]);
actions!(Counter, [Increment]);
```

```rust
cx.bind_keys([
    KeyBinding::new("space", Increment, Some("Counter")),
    KeyBinding::new("q", Quit, Some("Counter")),
]);
```

```rust
div()
    .id("counter-root")
    .key_context("Counter")
    .track_focus(&self.focus_handle)
    .on_action(cx.listener(Counter::increment))
    .on_action(|_: &Quit, _window, cx| cx.quit())
```

**Focus** — a `FocusHandle` is created when the entity is constructed and claimed immediately, so the keybindings above actually fire:

```rust
let focus_handle = cx.focus_handle();
focus_handle.focus(window, cx);
```

**Custom element with animation** — `RippleElement` implements `Element` itself, drawing an expanding, fading ring with `PathBuilder`:

impl Element for RippleElement {
    fn paint(&mut self, ..., bounds: Bounds<Pixels>, ..., window: &mut Window, _cx: &mut App) {
        if self.t <= 0.0 {
            return;
        }
        let t = self.t;
        let scale = 1.0 - (1.0 - t).powi(3);
        let alpha = (1.0 - t).powf(1.8);
        // ... build a ring path sized by `scale`, faded by `alpha`
        if let Ok(path) = builder.build() {
            window.paint_path(path, hsla(0.6, 0.9, 0.88, alpha));
        }
    }
}
```

The animation is driven frame-by-frame. Each render schedules a callback for the next frame, which advances `ripple_t` and calls `cx.notify()` again — repeating until the ripple completes:

```rust
impl Render for Counter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ripple_active {
            let entity = cx.entity().clone();
            window.on_next_frame(move |_window, cx| {
                entity.update(cx, |this, cx| this.advance_ripple(cx));
            });
        }
        // ...
    }
}
```

**Bonus: window chrome** — regions of the view are marked as window controls. The titlebar is draggable, and the close button works:

```rust
div()
    .id("titlebar")
    .window_control_area(WindowControlArea::Drag)
    // ...
    .child(
        div()
            .id("close-btn")
            .window_control_area(WindowControlArea::Close)
            .on_click(|_event, window, _cx| {
                window.remove_window();
            }),
    )
```

Resizing and moving the window aren't implemented yet — only the close button.

## Backends

The `gpui_backend` placeholder currently offers only `gpui-unofficial`. A `gpui-ce` option is planned, pinned to a git revision until that crate's published version is current.

## How the template works

`cargo-generate.toml` defines two placeholders — `gpui_backend` and `example` — and a post-generation hook (`hooks/post.rhai`) that deletes the placeholder `src/`, renames the chosen `starters/<example>/` to `src/`, and removes the rest of `starters/`. The result is a normal single-crate Cargo project containing only the starter you picked.

## Adding a starter

Add a new directory under `starters/<name>/` containing a `main.rs`, then add `<name>` to the `choices` list for the `example` placeholder in `cargo-generate.toml`.

## License

Apache-2.0

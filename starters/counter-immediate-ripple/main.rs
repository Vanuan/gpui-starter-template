use gpui::*;
use gpui::{App, ClickEvent, InteractiveElement, Stateful, Window};

use gpui::prelude::*;
use gpui_platform;
use std::f32::consts::TAU;

actions!(app, [Quit]);
actions!(Counter, [Increment]);

const RIPPLE_DURATION_FRAMES: f32 = 22.0;
const TITLEBAR_HEIGHT: f32 = 36.0;

pub trait InteractiveElementExt: InteractiveElement {
    /// Set the listener for a double click event.
    fn on_double_click(
        mut self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self
    where
        Self: Sized,
    {
        self.interactivity().on_click(move |event, window, cx| {
            if event.click_count() == 2 {
                listener(event, window, cx);
            }
        });
        self
    }
}

impl<E: InteractiveElement> InteractiveElementExt for Stateful<E> {}
impl InteractiveElementExt for Div {}

// ── RippleElement ────────────────────────────────────────────────────────────

struct RippleElement {
    t: f32,
}

impl Element for RippleElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size = Size {
            width: relative(1.).into(),
            height: relative(1.).into(),
        };
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _state: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        if self.t <= 0.0 {
            return;
        }

        let t = self.t;
        let scale = 1.0 - (1.0 - t).powi(3);
        let alpha = (1.0 - t).powf(1.8);

        let center = bounds.center();
        let max_r = bounds.size.width.min(bounds.size.height) / 2.0;
        let radius = max_r * scale;
        let stroke_width = px(max_r.as_f32() * 0.28 * (1.0 - t * 0.7));

        let segments = 128usize;
        let mut builder = PathBuilder::stroke(stroke_width);
        builder.move_to(point(center.x + radius, center.y));
        for i in 1..=segments {
            let angle = (i as f32 / segments as f32) * TAU;
            builder.line_to(point(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            ));
        }

        if let Ok(path) = builder.build() {
            window.paint_path(path, hsla(0.6, 0.9, 0.88, alpha));
        }
    }
}

impl IntoElement for RippleElement {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

// ── Counter ──────────────────────────────────────────────────────────────────

struct TitleBarState {
    should_move: bool,
}

struct Counter {
    value: i32,
    focus_handle: FocusHandle,
    ripple_t: f32,
    ripple_active: bool,
}

impl Counter {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);
        Self {
            value: 0,
            focus_handle,
            ripple_t: 0.0,
            ripple_active: false,
        }
    }

    fn increment(&mut self, _: &Increment, _window: &mut Window, cx: &mut Context<Self>) {
        self.value += 1;
        self.ripple_t = 0.001;
        self.ripple_active = true;
        cx.notify();
    }

    fn advance_ripple(&mut self, cx: &mut Context<Self>) {
        if !self.ripple_active {
            return;
        }
        self.ripple_t += 1.0 / RIPPLE_DURATION_FRAMES;
        if self.ripple_t >= 1.0 {
            self.ripple_t = 0.0;
            self.ripple_active = false;
        }
        cx.notify();
    }
}

impl Render for Counter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.ripple_active {
            let entity = cx.entity().clone();
            window.on_next_frame(move |_window, cx| {
                entity.update(cx, |this, cx| this.advance_ripple(cx));
            });
        }

        let ripple_t = self.ripple_t;
        let value = self.value;
        let button_size = px(160.0);
        let is_linux = cfg!(target_os = "linux");
        let is_macos = cfg!(target_os = "macos");
        let is_client_decorated = matches!(window.window_decorations(), Decorations::Client { .. });
        let is_web = cfg!(target_family = "wasm");
        let state = window.use_state(cx, |_, _| TitleBarState { should_move: false });

        div()
            .id("counter-root")
            .key_context("Counter")
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Counter::increment))
            .on_action(|_: &Quit, _window, cx| cx.quit())
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0x0f0f0f))
            // ── Titlebar ──────────────────────────────────────────────────
            // The drag region is registered via .window_control_area() on the
            // div itself — no custom element needed.
            .child(
                div()
                    .id("titlebar")
                    .w_full()
                    .h(px(TITLEBAR_HEIGHT))
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .when(is_linux, |this| {
                        this.on_double_click(|_, window, _| window.zoom_window())
                    })
                    .when(is_macos, |this| {
                        this.on_double_click(|_, window, _| window.titlebar_double_click())
                    })
                    .on_mouse_down_out(window.listener_for(&state, |state, _, _, _| {
                        state.should_move = false;
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        window.listener_for(&state, |state, _, _, _| {
                            state.should_move = true;
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        window.listener_for(&state, |state, _, _, _| {
                            state.should_move = false;
                        }),
                    )
                    .on_mouse_move(window.listener_for(&state, |state, _, window, _| {
                        if state.should_move {
                            state.should_move = false;
                            window.start_window_move();
                        }
                    }))
                    // Marks this div's bounds as the window drag region
                    .window_control_area(WindowControlArea::Drag)
                    // Title — centred
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .justify_center()
                            .text_color(rgba(0xffffff55))
                            .text_size(px(13.0))
                            .child("Counter"),
                    )
                    // Close button — right side
                    // Rendered after the drag region so its hitbox wins on click
                    .child(
                        div()
                            .id("close-btn")
                            .w(px(TITLEBAR_HEIGHT))
                            .h(px(TITLEBAR_HEIGHT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .text_color(rgba(0xffffff33))
                            .text_size(px(14.0))
                            .child("✕")
                            // Override: mark this as a non-drag area so clicks
                            // don't get swallowed by the parent drag region
                            .window_control_area(WindowControlArea::Close)
                            .on_click(|_event, window, _cx| {
                                window.remove_window();
                            }),
                    ),
            )
            // ── Counter content ───────────────────────────────────────────
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(24.0))
                    .child(
                        div()
                            .id("ripple-button")
                            .w(button_size)
                            .h(button_size)
                            .rounded_full()
                            .border(px(2.0))
                            .border_color(rgb(0x3b82f6))
                            .bg(rgb(0x1d4ed8))
                            .cursor_pointer()
                            .overflow_hidden()
                            .relative()
                            .on_click(cx.listener(|this, _event, window, cx| {
                                this.increment(&Increment, window, cx);
                            }))
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .child(RippleElement { t: ripple_t }),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_color(rgb(0xffffff))
                                    .text_size(px(48.0))
                                    .font_weight(FontWeight::BOLD)
                                    .child(format!("{}", value)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .child(kbd_hint("space", "increment"))
                            .child(
                                div()
                                    .text_color(rgba(0xffffff18))
                                    .text_size(px(11.0))
                                    .child("·"),
                            )
                            .child(kbd_hint("q", "quit")),
                    ),
            )
    }
}

fn kbd_hint(key: &'static str, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .px(px(8.0))
                .py(px(3.0))
                .rounded(px(5.0))
                .border(px(1.0))
                .border_color(rgba(0xffffff18))
                .bg(rgba(0xffffff0a))
                .text_color(rgba(0xffffff55))
                .text_size(px(11.0))
                .child(key),
        )
        .child(
            div()
                .text_color(rgba(0xffffff28))
                .text_size(px(11.0))
                .child(label),
        )
}

// ── Main ─────────────────────────────────────────────────────────────────────

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("space", Increment, Some("Counter")),
            KeyBinding::new("q", Quit, Some("Counter")),
        ]);

        let bounds = Bounds::centered(None, size(px(360.), px(420.)), cx);

        let _ = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(SharedString::from("Counter")),
                    appears_transparent: false,
                    traffic_light_position: None,
                }),
                window_background: WindowBackgroundAppearance::Opaque,
                is_resizable: false,
                window_decorations: Some(WindowDecorations::Client),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| Counter::new(window, cx)),
        );
    });
}

use gpui::*;
use gpui_platform;

struct Square;
impl Element for Square {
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
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        w: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut s = Style::default();
        s.size = Size {
            width: px(100.0).into(),
            height: px(100.0).into(),
        };
        (w.request_layout(s, [], cx), ())
    }
    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
    }
    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        b: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        w: &mut Window,
        _: &mut App,
    ) {
        let mut p = PathBuilder::stroke(px(3.0));
        p.move_to(b.origin);
        p.line_to(b.top_right());
        p.line_to(b.bottom_right());
        p.line_to(b.bottom_left());
        p.close();
        if let Ok(path) = p.build() {
            w.paint_path(path, rgb(0x3b82f6));
        }
    }
}
impl IntoElement for Square {
    type Element = Self;
    fn into_element(self) -> Self {
        self
    }
}

struct AppEntity {
    clicks: i32,
}
impl Render for AppEntity {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x0f0f0f))
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("box")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    }))
                    .child(Square)
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(rgb(0xffffff))
                            .text_size(px(32.0))
                            .font_weight(FontWeight::BOLD)
                            .child(format!("{}", self.clicks)),
                    ),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx| {
        let _ = cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| AppEntity { clicks: 0 })
        });
    });
}

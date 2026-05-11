use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Program, Stroke};
use iced::widget::{stack, svg};
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Theme};

use crate::app::Message;
use crate::pad::PadState;

const VIEW_W: f32 = 1117.0;
const VIEW_H: f32 = 892.0;
const PANEL_HEIGHT: f32 = 320.0;

const TEMPLATE: &str = include_str!("../assets/dualsense.svg");

const STYLE_OFF: &str = "fill:none;stroke:#cccccc;stroke-width:4px;";
const STYLE_ON: &str = "fill:#5cb6ff;stroke:#5cb6ff;stroke-width:4px;";
const STYLE_DIM: &str = "fill:none;stroke:#555555;stroke-width:4px;";
const PS_FILL_OFF: &str = "fill:#cccccc;fill-rule:nonzero;";
const PS_FILL_ON: &str = "fill:#5cb6ff;fill-rule:nonzero;";
const PS_FILL_DIM: &str = "fill:#555555;fill-rule:nonzero;";

fn style_for(active: bool, connected: bool) -> &'static str {
    match (connected, active) {
        (false, _) => STYLE_DIM,
        (true, false) => STYLE_OFF,
        (true, true) => STYLE_ON,
    }
}

fn render_svg(state: &PadState) -> Vec<u8> {
    let b = &state.buttons;
    let c = state.connected;

    let ps_fill = match (c, b.mode) {
        (false, _) => PS_FILL_DIM,
        (true, false) => PS_FILL_OFF,
        (true, true) => PS_FILL_ON,
    };

    TEMPLATE
        .replace("__STYLE_DPAD_UP__", style_for(b.dpad_up, c))
        .replace("__STYLE_DPAD_DOWN__", style_for(b.dpad_down, c))
        .replace("__STYLE_DPAD_LEFT__", style_for(b.dpad_left, c))
        .replace("__STYLE_DPAD_RIGHT__", style_for(b.dpad_right, c))
        .replace("__STYLE_CROSS__", style_for(b.south, c))
        .replace("__STYLE_CIRCLE__", style_for(b.east, c))
        .replace("__STYLE_SQUARE__", style_for(b.west, c))
        .replace("__STYLE_TRIANGLE__", style_for(b.north, c))
        .replace("__STYLE_L1__", style_for(b.l1, c))
        .replace("__STYLE_R1__", style_for(b.r1, c))
        .replace("__STYLE_L2__", style_for(false, c))
        .replace("__STYLE_R2__", style_for(false, c))
        .replace("__STYLE_CREATE__", style_for(b.select, c))
        .replace("__STYLE_OPTIONS__", style_for(b.start, c))
        .replace("__STYLE_PS_FILL__", ps_fill)
        .into_bytes()
}

pub struct Highlights<'a> {
    pub state: &'a PadState,
}

impl<'a> Program<Message, Theme, Renderer> for Highlights<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry<Renderer>> {
        let mut frame = Frame::new(renderer, bounds.size());
        let scale = (bounds.width / VIEW_W).min(bounds.height / VIEW_H);
        let ox = (bounds.width - VIEW_W * scale) * 0.5;
        let oy = (bounds.height - VIEW_H * scale) * 0.5;
        frame.translate(iced::Vector::new(ox, oy));
        frame.scale(scale);

        let palette = theme.extended_palette();
        let connected = self.state.connected;
        let accent = palette.primary.base.color;
        let accent = if connected {
            accent
        } else {
            Color { a: 0.35, ..accent }
        };
        let line = palette.background.base.text;
        let line = Color {
            a: if connected { 0.85 } else { 0.3 },
            ..line
        };

        let b = &self.state.buttons;

        // Analog trigger fills (clip to trigger shapes via rectangle masks).
        if self.state.l2 > 0.01 {
            frame.fill(&l2_fill(self.state.l2), accent);
        }
        if self.state.r2 > 0.01 {
            frame.fill(&r2_fill(self.state.r2), accent);
        }

        // Stick caps — translate with axis input.
        draw_stick_cap(
            &mut frame,
            Point::new(351.764, 528.548),
            self.state.left_stick,
            b.l3,
            line,
            accent,
        );
        draw_stick_cap(
            &mut frame,
            Point::new(763.456, 528.548),
            self.state.right_stick,
            b.r3,
            line,
            accent,
        );

        if !connected {
            let label = canvas::Text {
                content: "no controller detected".into(),
                position: Point::new(VIEW_W * 0.5, VIEW_H - 30.0),
                color: palette.background.base.text,
                size: 36.0.into(),
                align_x: iced::widget::text::Alignment::Center,
                align_y: iced::alignment::Vertical::Center,
                ..canvas::Text::default()
            };
            frame.fill_text(label);
        }

        vec![frame.into_geometry()]
    }
}

fn stroke(color: Color, width: f32) -> Stroke<'static> {
    Stroke::default()
        .with_color(color)
        .with_width(width)
        .with_line_cap(LineCap::Round)
        .with_line_join(LineJoin::Round)
}

fn l2_fill(value: f32) -> Path {
    let v = value.clamp(0.0, 1.0);
    let h = 110.916 * v;
    let y_top = 116.785 - h;
    Path::new(|p| {
        p.move_to(Point::new(138.0, 116.785));
        p.line_to(Point::new(252.212, 116.785));
        p.line_to(Point::new(252.212, y_top));
        p.line_to(Point::new(138.0, y_top));
        p.close();
    })
}

fn r2_fill(value: f32) -> Path {
    let v = value.clamp(0.0, 1.0);
    let h = 110.916 * v;
    let y_top = 116.785 - h;
    Path::new(|p| {
        p.move_to(Point::new(866.471, 116.785));
        p.line_to(Point::new(980.685, 116.785));
        p.line_to(Point::new(980.685, y_top));
        p.line_to(Point::new(866.471, y_top));
        p.close();
    })
}

fn draw_stick_cap(
    frame: &mut Frame,
    center: Point,
    axis: (f32, f32),
    pressed: bool,
    line: Color,
    accent: Color,
) {
    let inner_r = 57.193;
    let travel = 30.0;
    let cap_center = Point::new(center.x + axis.0 * travel, center.y + axis.1 * travel);
    let cap = Path::circle(cap_center, inner_r);

    let fill = if pressed {
        accent
    } else {
        Color {
            a: 0.9,
            ..Color::from_rgb(0.12, 0.12, 0.12)
        }
    };
    frame.fill(&cap, fill);
    frame.stroke(&cap, stroke(line, 3.5));

    let moved = axis.0.abs() > 0.03 || axis.1.abs() > 0.03;
    if moved && !pressed {
        let ring = Path::circle(cap_center, inner_r - 4.0);
        frame.stroke(&ring, stroke(Color { a: 0.6, ..accent }, 2.0));
    }
}

pub fn view<'a>(state: &'a PadState) -> Element<'a, Message> {
    let body: Element<'a, Message> = svg(svg::Handle::from_memory(render_svg(state)))
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    let overlay: Element<'a, Message> = canvas::Canvas::new(Highlights { state })
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

    iced::widget::container(stack![body, overlay])
        .width(Length::Fill)
        .height(Length::Fixed(PANEL_HEIGHT))
        .into()
}

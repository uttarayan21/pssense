use iced::border::Radius;
use iced::widget::canvas::{self, Frame, Geometry, LineCap, LineJoin, Path, Program, Stroke};
use iced::widget::{stack, svg};
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::app::Message;
use crate::pad::PadState;

const VIEW_W: f32 = 1117.0;
const VIEW_H: f32 = 892.0;
const PANEL_HEIGHT: f32 = 320.0;

const BODY_SVG: &[u8] = include_bytes!("../assets/dualsense.svg");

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

        // Face buttons (svg circles at these centers, r=34.957)
        let face_r = 34.957;
        for (cx, cy, on) in [
            (934.0, 288.0, b.north),
            (1004.0, 358.0, b.east),
            (934.0, 428.0, b.south),
            (864.0, 358.0, b.west),
        ] {
            if on {
                frame.fill(&Path::circle(Point::new(cx, cy), face_r), accent);
            }
        }

        // D-pad approximated bounding boxes (matches the svg paths visually).
        let dpad_arms = [
            (b.dpad_up, 144.0, 251.0, 70.0, 90.0),
            (b.dpad_down, 144.0, 382.0, 70.0, 90.0),
            (b.dpad_left, 200.0, 322.0, 85.0, 71.0),
            (b.dpad_right, 72.0, 322.0, 85.0, 71.0),
        ];
        for (on, x, y, w, h) in dpad_arms {
            if on {
                let p = Path::rounded_rectangle(
                    Point::new(x, y),
                    Size::new(w, h),
                    Radius::new(20.0),
                );
                frame.fill(&p, accent);
            }
        }

        // L1 / R1 — approximated by overlaying a thin curved-rectangle path roughly under the SVG l1/r1.
        if b.l1 {
            frame.fill(&l1_path(), accent);
        }
        if b.r1 {
            frame.fill(&r1_path(), accent);
        }

        // L2 / R2 analog: draw a fill bar inside the L2/R2 trigger region (top of horns).
        if self.state.l2 > 0.01 {
            frame.fill(&l2_fill(self.state.l2), accent);
        }
        if self.state.r2 > 0.01 {
            frame.fill(&r2_fill(self.state.r2), accent);
        }

        // Create / Options pills (the svg paths are tilted ovals).
        if b.select {
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(255.0, 197.0),
                    Size::new(30.0, 55.0),
                    Radius::new(14.0),
                ),
                accent,
            );
        }
        if b.start {
            frame.fill(
                &Path::rounded_rectangle(
                    Point::new(832.0, 197.0),
                    Size::new(30.0, 55.0),
                    Radius::new(14.0),
                ),
                accent,
            );
        }

        // Mute pill
        // (no gilrs button — leave as outline only)

        // Sticks: outer well already drawn by SVG. Draw moving thumb cap.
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

        // PS button highlight
        if b.mode {
            // The PS logo path bounds ~ (520..588, 484..548).
            let p = Path::rounded_rectangle(
                Point::new(515.0, 480.0),
                Size::new(80.0, 75.0),
                Radius::new(38.0),
            );
            frame.fill(&p, Color { a: 0.55, ..accent });
        }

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

fn l1_path() -> Path {
    // Mirrors SVG l1 path: M 122.514,180.513 c0.736,-29.244 151.654,-71.59 148.099,-18.465 ...
    Path::new(|p| {
        p.move_to(Point::new(122.514, 180.513));
        p.bezier_curve_to(
            Point::new(123.25, 151.269),
            Point::new(274.168, 108.923),
            Point::new(270.613, 162.048),
        );
        p.bezier_curve_to(
            Point::new(261.095, 158.651),
            Point::new(249.051, 157.681),
            Point::new(234.386, 159.228),
        );
        p.bezier_curve_to(
            Point::new(194.994, 163.382),
            Point::new(157.163, 170.645),
            Point::new(122.514, 180.513),
        );
        p.close();
    })
}

fn r1_path() -> Path {
    Path::new(|p| {
        p.move_to(Point::new(995.675, 180.421));
        p.bezier_curve_to(
            Point::new(994.939, 151.177),
            Point::new(844.021, 108.831),
            Point::new(847.576, 161.956),
        );
        p.bezier_curve_to(
            Point::new(857.094, 158.559),
            Point::new(869.138, 157.589),
            Point::new(883.803, 159.136),
        );
        p.bezier_curve_to(
            Point::new(923.195, 163.29),
            Point::new(961.026, 170.553),
            Point::new(995.675, 180.421),
        );
        p.close();
    })
}

fn l2_fill(value: f32) -> Path {
    // SVG l2: M 252.212,116.785 l-114.214,0 c-12.312,0 1.248,-110.916 78.919,-110.916 c37.32,-0 51.81,110.916 35.295,110.916 Z
    // We draw an analog fill from bottom (y=116.785) upward proportionally.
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
        Color { a: 0.85, ..Color::from_rgb(0.12, 0.12, 0.12) }
    };
    frame.fill(&cap, fill);
    frame.stroke(&cap, stroke(line, 3.5));
    // Small accent ring when moved.
    let moved = axis.0.abs() > 0.03 || axis.1.abs() > 0.03;
    if moved && !pressed {
        let ring = Path::circle(cap_center, inner_r - 4.0);
        frame.stroke(&ring, stroke(Color { a: 0.6, ..accent }, 2.0));
    }
}

pub fn view<'a>(state: &'a PadState) -> Element<'a, Message> {
    let body: Element<'a, Message> = svg(svg::Handle::from_memory(BODY_SVG))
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

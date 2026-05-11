use iced::border::Radius;
use iced::widget::canvas::{self, Frame, Geometry, Path, Program, Stroke};
use iced::{mouse, Color, Element, Length, Point, Rectangle, Renderer, Size, Theme};

use crate::app::Message;
use crate::pad::PadState;

const VIEW_W: f32 = 400.0;
const VIEW_H: f32 = 220.0;

pub struct Controller<'a> {
    pub state: &'a PadState,
}

impl<'a> Program<Message, Theme, Renderer> for Controller<'a> {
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
        let offset_x = (bounds.width - VIEW_W * scale) * 0.5;
        let offset_y = (bounds.height - VIEW_H * scale) * 0.5;
        frame.translate(iced::Vector::new(offset_x, offset_y));
        frame.scale(scale);

        let palette = theme.extended_palette();
        let connected = self.state.connected;
        let shell = palette.background.weak.color;
        let well = palette.background.strong.color;
        let outline = palette.background.weakest.color;
        let muted_text = palette.background.base.text;
        let active = palette.primary.base.color;
        let dim = |c: Color| {
            let f = if connected { 1.0 } else { 0.4 };
            Color::from_rgba(c.r * f + (1.0 - f) * 0.2, c.g * f + (1.0 - f) * 0.2, c.b * f + (1.0 - f) * 0.2, c.a)
        };

        let body = Path::rounded_rectangle(
            Point::new(40.0, 50.0),
            Size::new(320.0, 110.0),
            Radius::new(28.0),
        );
        frame.fill(&body, dim(shell));
        let left_grip = Path::circle(Point::new(110.0, 165.0), 45.0);
        let right_grip = Path::circle(Point::new(290.0, 165.0), 45.0);
        frame.fill(&left_grip, dim(shell));
        frame.fill(&right_grip, dim(shell));

        let touchpad = Path::rounded_rectangle(
            Point::new(150.0, 60.0),
            Size::new(100.0, 36.0),
            Radius::new(8.0),
        );
        frame.fill(&touchpad, dim(well));
        frame.stroke(
            &touchpad,
            Stroke::default().with_color(dim(outline)).with_width(1.0),
        );

        let buttons = &self.state.buttons;

        let l1 = Path::rounded_rectangle(
            Point::new(70.0, 38.0),
            Size::new(46.0, 12.0),
            Radius::new(5.0),
        );
        frame.fill(&l1, dim(pick(active, well, buttons.l1)));
        let r1 = Path::rounded_rectangle(
            Point::new(284.0, 38.0),
            Size::new(46.0, 12.0),
            Radius::new(5.0),
        );
        frame.fill(&r1, dim(pick(active, well, buttons.r1)));

        draw_trigger(&mut frame, Point::new(70.0, 22.0), self.state.l2, well, active, dim);
        draw_trigger(&mut frame, Point::new(284.0, 22.0), self.state.r2, well, active, dim);

        draw_dpad(&mut frame, Point::new(110.0, 115.0), buttons, well, active, dim);

        draw_face_buttons(
            &mut frame,
            Point::new(290.0, 115.0),
            buttons,
            well,
            active,
            muted_text,
            dim,
        );

        draw_stick(
            &mut frame,
            Point::new(165.0, 145.0),
            self.state.left_stick,
            buttons.l3,
            well,
            outline,
            active,
            dim,
        );
        draw_stick(
            &mut frame,
            Point::new(235.0, 145.0),
            self.state.right_stick,
            buttons.r3,
            well,
            outline,
            active,
            dim,
        );

        let create = Path::rounded_rectangle(
            Point::new(130.0, 64.0),
            Size::new(14.0, 8.0),
            Radius::new(3.0),
        );
        frame.fill(&create, dim(pick(active, well, buttons.select)));
        let options = Path::rounded_rectangle(
            Point::new(256.0, 64.0),
            Size::new(14.0, 8.0),
            Radius::new(3.0),
        );
        frame.fill(&options, dim(pick(active, well, buttons.start)));

        let ps = Path::circle(Point::new(200.0, 130.0), 6.0);
        frame.fill(&ps, dim(pick(active, well, buttons.mode)));

        if !connected {
            let label = canvas::Text {
                content: "no controller".into(),
                position: Point::new(VIEW_W * 0.5, VIEW_H * 0.5),
                color: palette.background.base.text,
                size: 16.0.into(),
                align_x: iced::widget::text::Alignment::Center,
                align_y: iced::alignment::Vertical::Center,
                ..canvas::Text::default()
            };
            frame.fill_text(label);
        }

        vec![frame.into_geometry()]
    }
}

fn pick(active: Color, inactive: Color, on: bool) -> Color {
    if on {
        active
    } else {
        inactive
    }
}

fn draw_trigger(
    frame: &mut Frame,
    top_left: Point,
    value: f32,
    well: Color,
    active: Color,
    dim: impl Fn(Color) -> Color,
) {
    let w = 46.0;
    let h = 14.0;
    let bg = Path::rounded_rectangle(top_left, Size::new(w, h), Radius::new(5.0));
    frame.fill(&bg, dim(well));
    let v = value.clamp(0.0, 1.0);
    if v > 0.001 {
        let filled_w = w * v;
        let fill = Path::rounded_rectangle(top_left, Size::new(filled_w, h), Radius::new(5.0));
        frame.fill(&fill, dim(active));
    }
}

fn draw_dpad(
    frame: &mut Frame,
    center: Point,
    b: &crate::pad::ButtonSet,
    well: Color,
    active: Color,
    dim: impl Fn(Color) -> Color,
) {
    let arm = 14.0;
    let thick = 12.0;
    let radius = Radius::new(3.0);
    let up = Path::rounded_rectangle(
        Point::new(center.x - thick / 2.0, center.y - arm - thick / 2.0),
        Size::new(thick, arm),
        radius,
    );
    let down = Path::rounded_rectangle(
        Point::new(center.x - thick / 2.0, center.y + thick / 2.0),
        Size::new(thick, arm),
        radius,
    );
    let left = Path::rounded_rectangle(
        Point::new(center.x - arm - thick / 2.0, center.y - thick / 2.0),
        Size::new(arm, thick),
        radius,
    );
    let right = Path::rounded_rectangle(
        Point::new(center.x + thick / 2.0, center.y - thick / 2.0),
        Size::new(arm, thick),
        radius,
    );
    let hub = Path::rectangle(
        Point::new(center.x - thick / 2.0, center.y - thick / 2.0),
        Size::new(thick, thick),
    );
    frame.fill(&up, dim(pick(active, well, b.dpad_up)));
    frame.fill(&down, dim(pick(active, well, b.dpad_down)));
    frame.fill(&left, dim(pick(active, well, b.dpad_left)));
    frame.fill(&right, dim(pick(active, well, b.dpad_right)));
    frame.fill(&hub, dim(well));
}

fn draw_face_buttons(
    frame: &mut Frame,
    center: Point,
    b: &crate::pad::ButtonSet,
    well: Color,
    active: Color,
    text_color: Color,
    dim: impl Fn(Color) -> Color,
) {
    let r = 9.0;
    let off = 16.0;
    let positions = [
        (Point::new(center.x, center.y - off), b.north, "△"),
        (Point::new(center.x + off, center.y), b.east, "○"),
        (Point::new(center.x, center.y + off), b.south, "×"),
        (Point::new(center.x - off, center.y), b.west, "□"),
    ];
    for (p, on, glyph) in positions {
        let path = Path::circle(p, r);
        frame.fill(&path, dim(pick(active, well, on)));
        let label = canvas::Text {
            content: glyph.to_string(),
            position: p,
            color: text_color,
            size: 11.0.into(),
            align_x: iced::widget::text::Alignment::Center,
            align_y: iced::alignment::Vertical::Center,
            ..canvas::Text::default()
        };
        frame.fill_text(label);
    }
}

fn draw_stick(
    frame: &mut Frame,
    center: Point,
    axis: (f32, f32),
    pressed: bool,
    well: Color,
    outline: Color,
    active: Color,
    dim: impl Fn(Color) -> Color,
) {
    let outer = 18.0;
    let inner = 12.0;
    let travel = 6.0;
    let well_path = Path::circle(center, outer);
    frame.fill(&well_path, dim(well));
    frame.stroke(
        &well_path,
        Stroke::default().with_color(dim(outline)).with_width(1.0),
    );
    let cap = Point::new(center.x + axis.0 * travel, center.y + axis.1 * travel);
    let cap_path = Path::circle(cap, inner);
    frame.fill(&cap_path, dim(pick(active, outline, pressed)));
}

pub fn view<'a>(state: &'a PadState) -> Element<'a, Message> {
    canvas::Canvas::new(Controller { state })
        .width(Length::Fill)
        .height(Length::Fixed(220.0))
        .into()
}

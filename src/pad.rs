use std::time::Duration;

use gilrs::{Axis, Button, EventType, Gilrs};
use iced::futures::{SinkExt, Stream};
use iced::{stream, Subscription};

use crate::app::Message;
use crate::touch::TouchUpdate;

#[derive(Debug, Clone, Default)]
pub struct PadState {
    pub connected: bool,
    pub left_stick: (f32, f32),
    pub right_stick: (f32, f32),
    pub l2: f32,
    pub r2: f32,
    pub buttons: ButtonSet,
    pub touches: [Option<(f32, f32)>; 2],
    pub touchpad_clicked: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ButtonSet {
    pub south: bool,
    pub east: bool,
    pub north: bool,
    pub west: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub l1: bool,
    pub r1: bool,
    pub l3: bool,
    pub r3: bool,
    pub select: bool,
    pub start: bool,
    pub mode: bool,
}

impl PadState {
    pub fn apply(&mut self, event: &EventType) {
        match *event {
            EventType::Connected => self.connected = true,
            EventType::Disconnected => {
                *self = PadState::default();
            }
            EventType::ButtonPressed(b, _) => self.set_button(b, true),
            EventType::ButtonReleased(b, _) => self.set_button(b, false),
            EventType::ButtonChanged(b, v, _) => match b {
                Button::LeftTrigger2 => self.l2 = v.clamp(0.0, 1.0),
                Button::RightTrigger2 => self.r2 = v.clamp(0.0, 1.0),
                _ => {}
            },
            EventType::AxisChanged(a, v, _) => {
                let v = v.clamp(-1.0, 1.0);
                match a {
                    Axis::LeftStickX => self.left_stick.0 = v,
                    Axis::LeftStickY => self.left_stick.1 = v,
                    Axis::RightStickX => self.right_stick.0 = v,
                    Axis::RightStickY => self.right_stick.1 = v,
                    Axis::LeftZ => self.l2 = v.abs(),
                    Axis::RightZ => self.r2 = v.abs(),
                    _ => {}
                }
            }
            _ => {}
        }
    }

    pub fn apply_touch(&mut self, t: &TouchUpdate) {
        self.touches = t.slots;
        self.touchpad_clicked = t.clicked;
    }

    fn set_button(&mut self, b: Button, on: bool) {
        let bs = &mut self.buttons;
        match b {
            Button::South => bs.south = on,
            Button::East => bs.east = on,
            Button::North => bs.north = on,
            Button::West => bs.west = on,
            Button::DPadUp => bs.dpad_up = on,
            Button::DPadDown => bs.dpad_down = on,
            Button::DPadLeft => bs.dpad_left = on,
            Button::DPadRight => bs.dpad_right = on,
            Button::LeftTrigger => bs.l1 = on,
            Button::RightTrigger => bs.r1 = on,
            Button::LeftThumb => bs.l3 = on,
            Button::RightThumb => bs.r3 = on,
            Button::Select => bs.select = on,
            Button::Start => bs.start = on,
            Button::Mode => bs.mode = on,
            Button::LeftTrigger2 => self.l2 = if on { 1.0 } else { 0.0 },
            Button::RightTrigger2 => self.r2 = if on { 1.0 } else { 0.0 },
            _ => {}
        }
    }
}

pub fn subscription() -> Subscription<Message> {
    Subscription::run(input_stream)
}

fn input_stream() -> impl Stream<Item = Message> {
    stream::channel(64, async |mut out| {
        let mut gilrs = match Gilrs::new() {
            Ok(g) => g,
            Err(e) => {
                tracing::error!(target: "pad", "gilrs init failed: {e}");
                return;
            }
        };
        let initial: Vec<_> = gilrs
            .gamepads()
            .map(|(id, gp)| (id, gp.name().to_string()))
            .collect();
        for (id, name) in initial {
            tracing::info!(target: "pad", "found {name}");
            let _ = out
                .send(Message::Pad(gilrs::Event::new(id, EventType::Connected)))
                .await;
        }
        loop {
            while let Some(ev) = gilrs.next_event() {
                let _ = out.send(Message::Pad(ev)).await;
            }
            tokio::time::sleep(Duration::from_millis(4)).await;
        }
    })
}

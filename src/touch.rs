use evdev::{AbsoluteAxisCode, Device, EventSummary, KeyCode, SynchronizationCode};
use iced::futures::{SinkExt, Stream};
use iced::{stream, Subscription};

use crate::app::Message;

const DS_VENDOR: u16 = 0x054c;
const DS_PRODUCT: u16 = 0x0ce6;
const TP_X_MAX: f32 = 1919.0;
const TP_Y_MAX: f32 = 1079.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TouchUpdate {
    pub slots: [Option<(f32, f32)>; 2],
    pub clicked: bool,
}

#[derive(Default, Clone, Copy)]
struct Slot {
    tracking_id: Option<i32>,
    x: Option<i32>,
    y: Option<i32>,
}

impl Slot {
    fn point(self) -> Option<(f32, f32)> {
        let id = self.tracking_id?;
        if id < 0 {
            return None;
        }
        let x = self.x? as f32 / TP_X_MAX;
        let y = self.y? as f32 / TP_Y_MAX;
        Some((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
    }
}

fn find_touchpad() -> Option<Device> {
    for (path, dev) in evdev::enumerate() {
        let id = dev.input_id();
        if id.vendor() != DS_VENDOR || id.product() != DS_PRODUCT {
            continue;
        }
        let name = dev.name().unwrap_or("");
        if name.to_ascii_lowercase().contains("touchpad") {
            tracing::info!(target: "touch", "found {} at {}", name, path.display());
            return Some(dev);
        }
    }
    None
}

pub fn subscription() -> Subscription<Message> {
    Subscription::run(touch_stream)
}

fn touch_stream() -> impl Stream<Item = Message> {
    stream::channel(64, async |mut out| {
        let dev = match find_touchpad() {
            Some(d) => d,
            None => {
                tracing::warn!(target: "touch", "DualSense touchpad evdev node not found");
                return;
            }
        };
        let mut events = match dev.into_event_stream() {
            Ok(s) => s,
            Err(e) => {
                tracing::error!(target: "touch", "event stream init failed: {e}");
                return;
            }
        };

        let mut slots: [Slot; 2] = [Slot::default(); 2];
        let mut current: usize = 0;
        let mut clicked = false;
        let mut last_emitted = TouchUpdate::default();

        loop {
            let ev = match events.next_event().await {
                Ok(ev) => ev,
                Err(e) => {
                    tracing::warn!(target: "touch", "read failed: {e}");
                    return;
                }
            };

            match ev.destructure() {
                EventSummary::Key(_, KeyCode::BTN_LEFT, value) => {
                    clicked = value != 0;
                }
                EventSummary::AbsoluteAxis(_, code, value) => match code {
                    AbsoluteAxisCode::ABS_MT_SLOT => {
                        if (value as usize) < slots.len() {
                            current = value as usize;
                        }
                    }
                    AbsoluteAxisCode::ABS_MT_TRACKING_ID => {
                        if let Some(s) = slots.get_mut(current) {
                            s.tracking_id = Some(value);
                            if value < 0 {
                                s.x = None;
                                s.y = None;
                            }
                        }
                    }
                    AbsoluteAxisCode::ABS_MT_POSITION_X => {
                        if let Some(s) = slots.get_mut(current) {
                            s.x = Some(value);
                            if s.tracking_id.is_none() {
                                s.tracking_id = Some(0);
                            }
                        }
                    }
                    AbsoluteAxisCode::ABS_MT_POSITION_Y => {
                        if let Some(s) = slots.get_mut(current) {
                            s.y = Some(value);
                            if s.tracking_id.is_none() {
                                s.tracking_id = Some(0);
                            }
                        }
                    }
                    _ => {}
                },
                EventSummary::Synchronization(_, SynchronizationCode::SYN_REPORT, _) => {
                    let snapshot = TouchUpdate {
                        slots: [slots[0].point(), slots[1].point()],
                        clicked,
                    };
                    if snapshot != last_emitted {
                        last_emitted = snapshot;
                        if out.send(Message::Touch(snapshot)).await.is_err() {
                            return;
                        }
                    }
                }
                _ => {}
            }
        }
    })
}

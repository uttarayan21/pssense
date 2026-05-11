use iced::widget::{
    button, checkbox, column, container, pick_list, row, rule, scrollable, slider, text, Space,
};
use iced::{Color, Element, Length, Subscription, Task, Theme};
use iced_aw::color_picker;
use std::time::Duration;

use crate::dsctl::{self, Battery, Device, Info};
use crate::pad::{self, PadState};
use crate::touch::{self, TouchUpdate};
use crate::trigger::{BowPreset, Trigger, TriggerKind, TriggerParams, WeaponPreset};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicLed {
    On,
    Off,
    Pulse,
}
impl MicLed {
    const ALL: [MicLed; 3] = [MicLed::Off, MicLed::On, MicLed::Pulse];
    fn as_arg(self) -> &'static str {
        match self {
            MicLed::On => "on",
            MicLed::Off => "off",
            MicLed::Pulse => "pulse",
        }
    }
}
impl std::fmt::Display for MicLed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MicLed::On => "On",
            MicLed::Off => "Off",
            MicLed::Pulse => "Pulse",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicMode {
    Chat,
    Asr,
    Both,
}
impl MicMode {
    const ALL: [MicMode; 3] = [MicMode::Chat, MicMode::Asr, MicMode::Both];
    fn as_arg(self) -> &'static str {
        match self {
            MicMode::Chat => "chat",
            MicMode::Asr => "asr",
            MicMode::Both => "both",
        }
    }
}
impl std::fmt::Display for MicMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            MicMode::Chat => "Chat",
            MicMode::Asr => "ASR",
            MicMode::Both => "Both",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpeakerRoute {
    Internal,
    Headphone,
    Both,
}
impl SpeakerRoute {
    const ALL: [SpeakerRoute; 3] = [
        SpeakerRoute::Internal,
        SpeakerRoute::Headphone,
        SpeakerRoute::Both,
    ];
    fn as_arg(self) -> &'static str {
        match self {
            SpeakerRoute::Internal => "internal",
            SpeakerRoute::Headphone => "headphone",
            SpeakerRoute::Both => "both",
        }
    }
}
impl std::fmt::Display for SpeakerRoute {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SpeakerRoute::Internal => "Internal",
            SpeakerRoute::Headphone => "Headphone",
            SpeakerRoute::Both => "Both",
        })
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    RefreshDevices,
    DevicesLoaded(Result<Vec<Device>, String>),
    DeviceSelected(Device),

    RefreshBattery,
    BatteryLoaded(Result<Option<Battery>, String>),

    RefreshInfo,
    InfoLoaded(Result<Info, String>),

    LightbarToggle(bool),
    LightbarColorPick,
    LightbarColorCancel,
    LightbarColorSubmit(Color),
    LightbarBrightness(u8),
    LightbarTick(u64),

    PlayerLeds(u8),
    LedBrightness(u8),

    MicToggle(bool),
    MicLedChanged(MicLed),
    MicModeChanged(MicMode),

    SpeakerChanged(SpeakerRoute),
    VolumeChanged(u8),
    VolumeCommit,

    AttenRumble(u8),
    AttenTrigger(u8),
    AttenuationTick(u64),

    TriggerTargetChanged(Trigger),
    TriggerKindChanged(TriggerKind),
    TriggerParamChanged(TriggerParamField, u8),
    WeaponPresetChanged(WeaponPreset),
    BowPresetChanged(BowPreset),
    TriggerTick(u64),

    PowerOff,

    CmdDone(Result<String, String>),

    Pad(gilrs::Event),
    Touch(TouchUpdate),
}

#[derive(Debug, Clone, Copy)]
pub enum TriggerParamField {
    FeedbackPos,
    FeedbackStrength,
    WeaponStart,
    WeaponStop,
    WeaponStrength,
    BowStart,
    BowStop,
    BowStrength,
    BowSnap,
    GallopStart,
    GallopStop,
    GallopFoot1,
    GallopFoot2,
    GallopFreq,
    MachineStart,
    MachineStop,
    MachineA,
    MachineB,
    MachineFreq,
    MachinePeriod,
    VibPos,
    VibAmp,
    VibFreq,
}

pub struct App {
    devices: Vec<Device>,
    selected_device: Option<Device>,

    battery: Option<Battery>,
    info: Option<Info>,

    lightbar_on: bool,
    lightbar_r: u8,
    lightbar_g: u8,
    lightbar_b: u8,
    lightbar_brightness: u8,

    player_leds: u8,
    led_brightness: u8,

    mic_on: bool,
    mic_led: MicLed,
    mic_mode: MicMode,

    speaker: SpeakerRoute,
    volume: u8,

    atten_rumble: u8,
    atten_trigger: u8,

    trigger_target: Trigger,
    trigger_params: TriggerParams,
    weapon_preset: WeaponPreset,
    bow_preset: BowPreset,

    lightbar_gen: u64,
    attenuation_gen: u64,
    trigger_gen: u64,

    show_color_picker: bool,

    pad: PadState,

    status: String,
    busy: bool,
}

const DEBOUNCE_MS: u64 = 200;

impl App {
    pub fn new() -> (Self, Task<Message>) {
        let state = Self {
            devices: Vec::new(),
            selected_device: None,
            battery: None,
            info: None,
            lightbar_on: true,
            lightbar_r: 0,
            lightbar_g: 0,
            lightbar_b: 255,
            lightbar_brightness: 255,
            player_leds: 0,
            led_brightness: 0,
            mic_on: true,
            mic_led: MicLed::Off,
            mic_mode: MicMode::Both,
            speaker: SpeakerRoute::Headphone,
            volume: 128,
            atten_rumble: 0,
            atten_trigger: 0,
            trigger_target: Trigger::Both,
            trigger_params: TriggerParams::default(),
            weapon_preset: WeaponPreset::Custom,
            bow_preset: BowPreset::Custom,
            lightbar_gen: 0,
            attenuation_gen: 0,
            trigger_gen: 0,
            show_color_picker: false,
            pad: PadState::default(),
            status: String::new(),
            busy: false,
        };
        let init = Task::batch([
            Task::perform(load_devices(), Message::DevicesLoaded),
            Task::perform(load_battery(None), Message::BatteryLoaded),
            Task::perform(load_info(None), Message::InfoLoaded),
        ]);
        (state, init)
    }

    pub fn title(&self) -> String {
        "pssense — DualSense control".into()
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([pad::subscription(), touch::subscription()])
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::RefreshDevices => {
                self.busy = true;
                Task::perform(load_devices(), Message::DevicesLoaded)
            }
            Message::DevicesLoaded(Ok(list)) => {
                self.busy = false;
                if list.is_empty() {
                    self.status = "no controller detected".into();
                } else if self.status == "no controller detected" {
                    self.status.clear();
                }
                if self.selected_device.is_none() {
                    self.selected_device = list.first().cloned();
                }
                self.devices = list;
                Task::none()
            }
            Message::DevicesLoaded(Err(e)) => {
                self.busy = false;
                self.status = e;
                Task::none()
            }
            Message::DeviceSelected(d) => {
                self.selected_device = Some(d);
                Task::batch([
                    Task::perform(
                        load_battery(self.selected_mac()),
                        Message::BatteryLoaded,
                    ),
                    Task::perform(load_info(self.selected_mac()), Message::InfoLoaded),
                ])
            }
            Message::RefreshBattery => Task::perform(
                load_battery(self.selected_mac()),
                Message::BatteryLoaded,
            ),
            Message::BatteryLoaded(Ok(b)) => {
                self.battery = b;
                Task::none()
            }
            Message::BatteryLoaded(Err(e)) => {
                self.status = e;
                Task::none()
            }
            Message::RefreshInfo => {
                Task::perform(load_info(self.selected_mac()), Message::InfoLoaded)
            }
            Message::InfoLoaded(Ok(i)) => {
                self.info = Some(i);
                Task::none()
            }
            Message::InfoLoaded(Err(e)) => {
                self.status = e;
                Task::none()
            }
            Message::LightbarToggle(on) => {
                self.lightbar_on = on;
                self.spawn(vec![
                    "lightbar".into(),
                    if on { "on".into() } else { "off".into() },
                ])
            }
            Message::LightbarColorPick => {
                self.show_color_picker = true;
                Task::none()
            }
            Message::LightbarColorCancel => {
                self.show_color_picker = false;
                Task::none()
            }
            Message::LightbarColorSubmit(c) => {
                self.show_color_picker = false;
                let [r, g, b, _] = c.into_rgba8();
                self.lightbar_r = r;
                self.lightbar_g = g;
                self.lightbar_b = b;
                self.apply_lightbar()
            }
            Message::LightbarBrightness(v) => {
                self.lightbar_brightness = v;
                self.debounce_lightbar()
            }
            Message::LightbarTick(token) => {
                if token == self.lightbar_gen {
                    self.apply_lightbar()
                } else {
                    Task::none()
                }
            }
            Message::PlayerLeds(n) => {
                self.player_leds = n;
                self.spawn(vec!["player-leds".into(), n.to_string()])
            }
            Message::LedBrightness(n) => {
                self.led_brightness = n;
                self.spawn(vec!["led-brightness".into(), n.to_string()])
            }
            Message::MicToggle(on) => {
                self.mic_on = on;
                self.spawn(vec![
                    "microphone".into(),
                    if on { "on".into() } else { "off".into() },
                ])
            }
            Message::MicLedChanged(m) => {
                self.mic_led = m;
                self.spawn(vec!["microphone-led".into(), m.as_arg().into()])
            }
            Message::MicModeChanged(m) => {
                self.mic_mode = m;
                self.spawn(vec!["microphone-mode".into(), m.as_arg().into()])
            }
            Message::SpeakerChanged(s) => {
                self.speaker = s;
                self.spawn(vec!["speaker".into(), s.as_arg().into()])
            }
            Message::VolumeChanged(v) => {
                self.volume = v;
                Task::none()
            }
            Message::VolumeCommit => {
                self.spawn(vec!["volume".into(), self.volume.to_string()])
            }
            Message::AttenRumble(v) => {
                self.atten_rumble = v;
                self.debounce_attenuation()
            }
            Message::AttenTrigger(v) => {
                self.atten_trigger = v;
                self.debounce_attenuation()
            }
            Message::AttenuationTick(token) => {
                if token == self.attenuation_gen {
                    self.apply_attenuation()
                } else {
                    Task::none()
                }
            }
            Message::TriggerTargetChanged(t) => {
                self.trigger_target = t;
                self.debounce_trigger()
            }
            Message::TriggerKindChanged(k) => {
                self.trigger_params.kind = k;
                self.debounce_trigger()
            }
            Message::TriggerParamChanged(field, v) => {
                let p = &mut self.trigger_params;
                use TriggerParamField as F;
                match field {
                    F::FeedbackPos => p.feedback_pos = v,
                    F::FeedbackStrength => p.feedback_strength = v,
                    F::WeaponStart => {
                        p.weapon_start = v;
                        if p.weapon_stop <= v {
                            p.weapon_stop = (v + 1).min(8);
                        }
                    }
                    F::WeaponStop => {
                        p.weapon_stop = v;
                        if p.weapon_start >= v {
                            p.weapon_start = v.saturating_sub(1).max(2);
                        }
                    }
                    F::WeaponStrength => p.weapon_strength = v,
                    F::BowStart => {
                        p.bow_start = v;
                        if p.bow_stop <= v {
                            p.bow_stop = (v + 1).min(8);
                        }
                    }
                    F::BowStop => {
                        p.bow_stop = v;
                        if p.bow_start >= v {
                            p.bow_start = v.saturating_sub(1).max(1);
                        }
                    }
                    F::BowStrength => p.bow_strength = v,
                    F::BowSnap => p.bow_snap = v,
                    F::GallopStart => {
                        p.gallop_start = v;
                        if p.gallop_stop <= v {
                            p.gallop_stop = (v + 1).min(9);
                        }
                    }
                    F::GallopStop => {
                        p.gallop_stop = v;
                        if p.gallop_start >= v {
                            p.gallop_start = v.saturating_sub(1);
                        }
                    }
                    F::GallopFoot1 => {
                        p.gallop_foot1 = v;
                        if p.gallop_foot2 <= v {
                            p.gallop_foot2 = (v + 1).min(7);
                        }
                    }
                    F::GallopFoot2 => {
                        p.gallop_foot2 = v;
                        if p.gallop_foot1 >= v {
                            p.gallop_foot1 = v.saturating_sub(1);
                        }
                    }
                    F::GallopFreq => p.gallop_freq = v,
                    F::MachineStart => {
                        p.machine_start = v;
                        if p.machine_stop <= v {
                            p.machine_stop = (v + 1).min(9);
                        }
                    }
                    F::MachineStop => {
                        p.machine_stop = v;
                        if p.machine_start >= v {
                            p.machine_start = v.saturating_sub(1).max(1);
                        }
                    }
                    F::MachineA => p.machine_a = v,
                    F::MachineB => p.machine_b = v,
                    F::MachineFreq => p.machine_freq = v,
                    F::MachinePeriod => p.machine_period = v,
                    F::VibPos => p.vib_pos = v,
                    F::VibAmp => p.vib_amp = v,
                    F::VibFreq => p.vib_freq = v,
                }
                self.weapon_preset = WeaponPreset::Custom;
                self.bow_preset = BowPreset::Custom;
                self.debounce_trigger()
            }
            Message::WeaponPresetChanged(preset) => {
                self.weapon_preset = preset;
                preset.apply_to(&mut self.trigger_params);
                self.debounce_trigger()
            }
            Message::BowPresetChanged(preset) => {
                self.bow_preset = preset;
                preset.apply_to(&mut self.trigger_params);
                self.debounce_trigger()
            }
            Message::TriggerTick(token) => {
                if token == self.trigger_gen {
                    self.apply_trigger()
                } else {
                    Task::none()
                }
            }
            Message::PowerOff => self.spawn(vec!["power-off".into()]),
            Message::Pad(ev) => {
                self.pad.apply(&ev.event);
                Task::none()
            }
            Message::Touch(t) => {
                self.pad.apply_touch(&t);
                Task::none()
            }
            Message::CmdDone(Ok(s)) => {
                self.busy = false;
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    self.status = trimmed.into();
                } else {
                    self.status = "ok".into();
                }
                Task::none()
            }
            Message::CmdDone(Err(e)) => {
                self.busy = false;
                self.status = format!("error: {e}");
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let header = row![
            text("Device:"),
            pick_list(
                self.devices.clone(),
                self.selected_device.clone(),
                Message::DeviceSelected
            )
            .placeholder("(none)"),
            button("Refresh").on_press(Message::RefreshDevices),
            Space::new().width(Length::Fill),
            text(self.battery_label()),
            button("↻").on_press(Message::RefreshBattery),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        let info = self.info_section();
        let lights = self.lightbar_section();
        let leds = self.leds_section();
        let mic = self.mic_section();
        let audio = self.audio_section();
        let haptics = self.haptics_section();
        let triggers = self.trigger_section();
        let danger = row![
            button(text("Power off (BT only)").color(Color::from_rgb8(0xff, 0x80, 0x80)))
                .on_press(Message::PowerOff),
        ];

        let status = text(if self.status.is_empty() {
            "ready".into()
        } else {
            self.status.clone()
        })
        .size(12);

        let body = column![
            crate::controller_art::view(&self.pad),
            header,
            rule::horizontal(2),
            info,
            rule::horizontal(2),
            lights,
            rule::horizontal(2),
            leds,
            rule::horizontal(2),
            mic,
            rule::horizontal(2),
            audio,
            rule::horizontal(2),
            haptics,
            rule::horizontal(2),
            triggers,
            rule::horizontal(2),
            danger,
            rule::horizontal(2),
            status,
        ]
        .spacing(10)
        .padding(16);

        scrollable(body).into()
    }

    fn selected_mac(&self) -> Option<String> {
        self.selected_device.as_ref().map(|d| d.mac.clone())
    }

    fn spawn(&mut self, args: Vec<String>) -> Task<Message> {
        self.busy = true;
        let device = self.selected_mac();
        Task::perform(
            async move { dsctl::run_device(device.as_deref(), args).await },
            Message::CmdDone,
        )
    }

    fn apply_lightbar(&mut self) -> Task<Message> {
        self.spawn(vec![
            "lightbar".into(),
            self.lightbar_r.to_string(),
            self.lightbar_g.to_string(),
            self.lightbar_b.to_string(),
            self.lightbar_brightness.to_string(),
        ])
    }

    fn apply_attenuation(&mut self) -> Task<Message> {
        self.spawn(vec![
            "attenuation".into(),
            self.atten_rumble.to_string(),
            self.atten_trigger.to_string(),
        ])
    }

    fn apply_trigger(&mut self) -> Task<Message> {
        let args = self.trigger_params.to_args(self.trigger_target);
        self.spawn(args)
    }

    fn debounce_lightbar(&mut self) -> Task<Message> {
        self.lightbar_gen = self.lightbar_gen.wrapping_add(1);
        debounce_tick(self.lightbar_gen, Message::LightbarTick)
    }

    fn debounce_attenuation(&mut self) -> Task<Message> {
        self.attenuation_gen = self.attenuation_gen.wrapping_add(1);
        debounce_tick(self.attenuation_gen, Message::AttenuationTick)
    }

    fn debounce_trigger(&mut self) -> Task<Message> {
        self.trigger_gen = self.trigger_gen.wrapping_add(1);
        debounce_tick(self.trigger_gen, Message::TriggerTick)
    }

    fn battery_label(&self) -> String {
        match &self.battery {
            Some(b) => format!("Battery: {}% ({})", b.level, b.state),
            None => "Battery: —".into(),
        }
    }

    fn info_section(&self) -> Element<'_, Message> {
        let header = row![
            text("Firmware").size(18),
            Space::new().width(Length::Fill),
            button("Refresh").on_press(Message::RefreshInfo),
        ]
        .align_y(iced::Alignment::Center);
        let body: Element<_> = match &self.info {
            None => text("(no info)").into(),
            Some(i) => column![
                kv("Hardware", i.hardware.as_deref()),
                kv("Build date", i.build_date.as_deref()),
                kv("Firmware", i.firmware.as_deref()),
                kv("Fw version", i.fw_version.as_deref()),
                kv("Sw series", i.sw_series.as_deref()),
                kv("Update version", i.update_version.as_deref()),
            ]
            .spacing(2)
            .into(),
        };
        column![header, body].spacing(6).into()
    }

    fn lightbar_section(&self) -> Element<'_, Message> {
        let current = Color::from_rgb8(self.lightbar_r, self.lightbar_g, self.lightbar_b);

        let swatch_btn = button(
            container(Space::new().width(Length::Fixed(96.0)).height(Length::Fixed(24.0)))
                .style(move |_| container::Style {
                    background: Some(iced::Background::Color(current)),
                    border: iced::Border {
                        color: Color::from_rgb8(0x44, 0x44, 0x44),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    ..container::Style::default()
                }),
        )
        .on_press(Message::LightbarColorPick)
        .padding(2);

        let picker = color_picker(
            self.show_color_picker,
            current,
            swatch_btn,
            Message::LightbarColorCancel,
            Message::LightbarColorSubmit,
        );

        column![
            row![
                text("Lightbar").size(18),
                Space::new().width(Length::Fill),
                checkbox(self.lightbar_on).label("Enabled").on_toggle(Message::LightbarToggle),
            ]
            .align_y(iced::Alignment::Center),
            row![
                text("Color").width(Length::Fixed(120.0)),
                picker,
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            slider_row(
                "Brightness",
                self.lightbar_brightness,
                0..=255,
                Message::LightbarBrightness
            ),
        ]
        .spacing(6)
        .into()
    }

    fn leds_section(&self) -> Element<'_, Message> {
        column![
            text("LEDs").size(18),
            slider_row(
                "Player LEDs",
                self.player_leds,
                0..=7,
                Message::PlayerLeds
            ),
            slider_row(
                "LED brightness",
                self.led_brightness,
                0..=2,
                Message::LedBrightness
            ),
        ]
        .spacing(6)
        .into()
    }

    fn mic_section(&self) -> Element<'_, Message> {
        column![
            row![
                text("Microphone").size(18),
                Space::new().width(Length::Fill),
                checkbox(self.mic_on).label("Enabled").on_toggle(Message::MicToggle),
            ]
            .align_y(iced::Alignment::Center),
            row![
                text("Mic LED").width(Length::Fixed(120.0)),
                pick_list(
                    MicLed::ALL.as_slice(),
                    Some(self.mic_led),
                    Message::MicLedChanged
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            row![
                text("Mic mode").width(Length::Fixed(120.0)),
                pick_list(
                    MicMode::ALL.as_slice(),
                    Some(self.mic_mode),
                    Message::MicModeChanged
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6)
        .into()
    }

    fn audio_section(&self) -> Element<'_, Message> {
        column![
            text("Audio").size(18),
            row![
                text("Speaker route").width(Length::Fixed(120.0)),
                pick_list(
                    SpeakerRoute::ALL.as_slice(),
                    Some(self.speaker),
                    Message::SpeakerChanged
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            row![
                text("Volume").width(Length::Fixed(120.0)),
                slider(0..=255_u8, self.volume, Message::VolumeChanged)
                    .on_release(Message::VolumeCommit),
                text(format!("{}", self.volume)).width(Length::Fixed(40.0)),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6)
        .into()
    }

    fn haptics_section(&self) -> Element<'_, Message> {
        column![
            text("Attenuation").size(18),
            slider_row("Rumble", self.atten_rumble, 0..=7, Message::AttenRumble),
            slider_row("Trigger", self.atten_trigger, 0..=7, Message::AttenTrigger),
        ]
        .spacing(6)
        .into()
    }

    fn trigger_section(&self) -> Element<'_, Message> {
        let mut col = column![
            text("Trigger effect").size(18),
            row![
                text("Target").width(Length::Fixed(120.0)),
                pick_list(
                    Trigger::ALL.as_slice(),
                    Some(self.trigger_target),
                    Message::TriggerTargetChanged
                ),
                Space::new().width(Length::Fixed(20.0)),
                text("Mode").width(Length::Fixed(60.0)),
                pick_list(
                    TriggerKind::ALL.as_slice(),
                    Some(self.trigger_params.kind),
                    Message::TriggerKindChanged
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6);

        use TriggerParamField as F;
        let p = &self.trigger_params;
        match p.kind {
            TriggerKind::Off => {}
            TriggerKind::Feedback => {
                col = col
                    .push(trig_slider("Position", p.feedback_pos, 0..=9, F::FeedbackPos))
                    .push(trig_slider(
                        "Strength",
                        p.feedback_strength,
                        0..=8,
                        F::FeedbackStrength,
                    ));
            }
            TriggerKind::Weapon => {
                col = col
                    .push(
                        row![
                            text("Preset").width(Length::Fixed(120.0)),
                            pick_list(
                                WeaponPreset::ALL.as_slice(),
                                Some(self.weapon_preset),
                                Message::WeaponPresetChanged,
                            ),
                        ]
                        .spacing(8)
                        .align_y(iced::Alignment::Center),
                    )
                    .push(trig_slider("Start", p.weapon_start, 2..=7, F::WeaponStart))
                    .push(trig_slider("Stop", p.weapon_stop, 3..=8, F::WeaponStop))
                    .push(trig_slider(
                        "Strength",
                        p.weapon_strength,
                        0..=8,
                        F::WeaponStrength,
                    ));
            }
            TriggerKind::Bow => {
                col = col
                    .push(
                        row![
                            text("Preset").width(Length::Fixed(120.0)),
                            pick_list(
                                BowPreset::ALL.as_slice(),
                                Some(self.bow_preset),
                                Message::BowPresetChanged,
                            ),
                        ]
                        .spacing(8)
                        .align_y(iced::Alignment::Center),
                    )
                    .push(trig_slider("Start", p.bow_start, 0..=8, F::BowStart))
                    .push(trig_slider("Stop", p.bow_stop, 0..=8, F::BowStop))
                    .push(trig_slider("Strength", p.bow_strength, 0..=8, F::BowStrength))
                    .push(trig_slider("Snap", p.bow_snap, 0..=8, F::BowSnap));
            }
            TriggerKind::Galloping => {
                col = col
                    .push(trig_slider("Start", p.gallop_start, 0..=8, F::GallopStart))
                    .push(trig_slider("Stop", p.gallop_stop, 0..=9, F::GallopStop))
                    .push(trig_slider("Foot 1", p.gallop_foot1, 0..=6, F::GallopFoot1))
                    .push(trig_slider("Foot 2", p.gallop_foot2, 0..=6, F::GallopFoot2))
                    .push(trig_slider("Frequency", p.gallop_freq, 0..=255, F::GallopFreq));
            }
            TriggerKind::Machine => {
                col = col
                    .push(trig_slider("Start", p.machine_start, 0..=8, F::MachineStart))
                    .push(trig_slider("Stop", p.machine_stop, 0..=9, F::MachineStop))
                    .push(trig_slider("Strength A", p.machine_a, 0..=7, F::MachineA))
                    .push(trig_slider("Strength B", p.machine_b, 0..=7, F::MachineB))
                    .push(trig_slider("Frequency", p.machine_freq, 0..=255, F::MachineFreq))
                    .push(trig_slider(
                        "Period",
                        p.machine_period,
                        0..=255,
                        F::MachinePeriod,
                    ));
            }
            TriggerKind::Vibration => {
                col = col
                    .push(trig_slider("Position", p.vib_pos, 0..=9, F::VibPos))
                    .push(trig_slider("Amplitude", p.vib_amp, 0..=8, F::VibAmp))
                    .push(trig_slider("Frequency", p.vib_freq, 0..=255, F::VibFreq));
            }
        }

        col.into()
    }
}

fn slider_row<'a>(
    label: &'a str,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    on_change: impl Fn(u8) -> Message + 'a,
) -> Element<'a, Message> {
    row![
        text(label).width(Length::Fixed(120.0)),
        slider(range, value, on_change),
        text(format!("{value}")).width(Length::Fixed(40.0)),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

fn trig_slider<'a>(
    label: &'a str,
    value: u8,
    range: std::ops::RangeInclusive<u8>,
    field: TriggerParamField,
) -> Element<'a, Message> {
    slider_row(label, value, range, move |v| {
        Message::TriggerParamChanged(field, v)
    })
}

fn kv<'a>(label: &'a str, value: Option<&'a str>) -> Element<'a, Message> {
    row![
        text(label).width(Length::Fixed(140.0)),
        text(value.unwrap_or("—")),
    ]
    .spacing(8)
    .into()
}

fn debounce_tick(token: u64, msg: impl Fn(u64) -> Message + Send + 'static) -> Task<Message> {
    Task::perform(
        async move {
            tokio::time::sleep(Duration::from_millis(DEBOUNCE_MS)).await;
            token
        },
        msg,
    )
}

async fn load_devices() -> Result<Vec<Device>, String> {
    let out = dsctl::run(["-l"]).await?;
    Ok(dsctl::parse_devices(&out))
}

async fn load_battery(device: Option<String>) -> Result<Option<Battery>, String> {
    let out = dsctl::run_device(device.as_deref(), ["battery"]).await?;
    Ok(dsctl::parse_battery(&out))
}

async fn load_info(device: Option<String>) -> Result<Info, String> {
    let out = dsctl::run_device(device.as_deref(), ["info"]).await?;
    Ok(dsctl::parse_info(&out))
}

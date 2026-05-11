use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Trigger {
    Left,
    Right,
    Both,
}

impl Trigger {
    pub const ALL: [Trigger; 3] = [Trigger::Left, Trigger::Right, Trigger::Both];

    pub fn as_arg(self) -> &'static str {
        match self {
            Trigger::Left => "left",
            Trigger::Right => "right",
            Trigger::Both => "both",
        }
    }
}

impl fmt::Display for Trigger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Trigger::Left => "Left",
            Trigger::Right => "Right",
            Trigger::Both => "Both",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TriggerKind {
    Off,
    Feedback,
    Weapon,
    Bow,
    Galloping,
    Machine,
    Vibration,
}

impl TriggerKind {
    pub const ALL: [TriggerKind; 7] = [
        TriggerKind::Off,
        TriggerKind::Feedback,
        TriggerKind::Weapon,
        TriggerKind::Bow,
        TriggerKind::Galloping,
        TriggerKind::Machine,
        TriggerKind::Vibration,
    ];
}

impl fmt::Display for TriggerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TriggerKind::Off => "Off",
            TriggerKind::Feedback => "Feedback",
            TriggerKind::Weapon => "Weapon",
            TriggerKind::Bow => "Bow",
            TriggerKind::Galloping => "Galloping",
            TriggerKind::Machine => "Machine",
            TriggerKind::Vibration => "Vibration",
        })
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TriggerParams {
    pub kind: TriggerKind,
    pub feedback_pos: u8,
    pub feedback_strength: u8,
    pub weapon_start: u8,
    pub weapon_stop: u8,
    pub weapon_strength: u8,
    pub bow_start: u8,
    pub bow_stop: u8,
    pub bow_strength: u8,
    pub bow_snap: u8,
    pub gallop_start: u8,
    pub gallop_stop: u8,
    pub gallop_foot1: u8,
    pub gallop_foot2: u8,
    pub gallop_freq: u8,
    pub machine_start: u8,
    pub machine_stop: u8,
    pub machine_a: u8,
    pub machine_b: u8,
    pub machine_freq: u8,
    pub machine_period: u8,
    pub vib_pos: u8,
    pub vib_amp: u8,
    pub vib_freq: u8,
}

impl Default for TriggerParams {
    fn default() -> Self {
        Self {
            kind: TriggerKind::Off,
            feedback_pos: 5,
            feedback_strength: 6,
            weapon_start: 2,
            weapon_stop: 6,
            weapon_strength: 7,
            bow_start: 1,
            bow_stop: 4,
            bow_strength: 5,
            bow_snap: 4,
            gallop_start: 1,
            gallop_stop: 8,
            gallop_foot1: 1,
            gallop_foot2: 3,
            gallop_freq: 5,
            machine_start: 1,
            machine_stop: 8,
            machine_a: 4,
            machine_b: 7,
            machine_freq: 5,
            machine_period: 4,
            vib_pos: 5,
            vib_amp: 6,
            vib_freq: 30,
        }
    }
}

impl TriggerParams {
    pub fn to_args(&self, target: Trigger) -> Vec<String> {
        let t = target.as_arg().to_string();
        let mut v = vec!["trigger".to_string(), t];
        match self.kind {
            TriggerKind::Off => v.push("off".into()),
            TriggerKind::Feedback => {
                v.push("feedback".into());
                v.push(self.feedback_pos.to_string());
                v.push(self.feedback_strength.to_string());
            }
            TriggerKind::Weapon => {
                v.push("weapon".into());
                v.push(self.weapon_start.to_string());
                v.push(self.weapon_stop.to_string());
                v.push(self.weapon_strength.to_string());
            }
            TriggerKind::Bow => {
                v.push("bow".into());
                v.push(self.bow_start.to_string());
                v.push(self.bow_stop.to_string());
                v.push(self.bow_strength.to_string());
                v.push(self.bow_snap.to_string());
            }
            TriggerKind::Galloping => {
                v.push("galloping".into());
                v.push(self.gallop_start.to_string());
                v.push(self.gallop_stop.to_string());
                v.push(self.gallop_foot1.to_string());
                v.push(self.gallop_foot2.to_string());
                v.push(self.gallop_freq.to_string());
            }
            TriggerKind::Machine => {
                v.push("machine".into());
                v.push(self.machine_start.to_string());
                v.push(self.machine_stop.to_string());
                v.push(self.machine_a.to_string());
                v.push(self.machine_b.to_string());
                v.push(self.machine_freq.to_string());
                v.push(self.machine_period.to_string());
            }
            TriggerKind::Vibration => {
                v.push("vibration".into());
                v.push(self.vib_pos.to_string());
                v.push(self.vib_amp.to_string());
                v.push(self.vib_freq.to_string());
            }
        }
        v
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WeaponPreset {
    #[default]
    Custom,
    Shortsword,
    Longsword,
    Heavysword,
    Pistol,
    Rifle,
}

impl WeaponPreset {
    pub const ALL: [WeaponPreset; 6] = [
        WeaponPreset::Custom,
        WeaponPreset::Shortsword,
        WeaponPreset::Longsword,
        WeaponPreset::Heavysword,
        WeaponPreset::Pistol,
        WeaponPreset::Rifle,
    ];

    pub fn values(self) -> Option<(u8, u8, u8)> {
        Some(match self {
            WeaponPreset::Custom => return None,
            WeaponPreset::Shortsword => (2, 4, 4),
            WeaponPreset::Longsword => (3, 6, 6),
            WeaponPreset::Heavysword => (4, 8, 8),
            WeaponPreset::Pistol => (2, 3, 7),
            WeaponPreset::Rifle => (3, 5, 8),
        })
    }

    pub fn apply_to(self, p: &mut TriggerParams) {
        if let Some((start, stop, strength)) = self.values() {
            p.weapon_start = start;
            p.weapon_stop = stop;
            p.weapon_strength = strength;
        }
    }
}

impl fmt::Display for WeaponPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            WeaponPreset::Custom => "Custom",
            WeaponPreset::Shortsword => "Shortsword",
            WeaponPreset::Longsword => "Longsword",
            WeaponPreset::Heavysword => "Heavysword",
            WeaponPreset::Pistol => "Pistol",
            WeaponPreset::Rifle => "Rifle",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BowPreset {
    #[default]
    Custom,
    Shortbow,
    Longbow,
    Crossbow,
    Compound,
}

impl BowPreset {
    pub const ALL: [BowPreset; 5] = [
        BowPreset::Custom,
        BowPreset::Shortbow,
        BowPreset::Longbow,
        BowPreset::Crossbow,
        BowPreset::Compound,
    ];

    pub fn values(self) -> Option<(u8, u8, u8, u8)> {
        Some(match self {
            BowPreset::Custom => return None,
            BowPreset::Shortbow => (1, 3, 4, 3),
            BowPreset::Longbow => (2, 5, 6, 5),
            BowPreset::Crossbow => (1, 3, 8, 8),
            BowPreset::Compound => (3, 7, 8, 3),
        })
    }

    pub fn apply_to(self, p: &mut TriggerParams) {
        if let Some((start, stop, strength, snap)) = self.values() {
            p.bow_start = start;
            p.bow_stop = stop;
            p.bow_strength = strength;
            p.bow_snap = snap;
        }
    }
}

impl fmt::Display for BowPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BowPreset::Custom => "Custom",
            BowPreset::Shortbow => "Shortbow",
            BowPreset::Longbow => "Longbow",
            BowPreset::Crossbow => "Crossbow",
            BowPreset::Compound => "Compound",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_args() {
        let p = TriggerParams {
            kind: TriggerKind::Weapon,
            weapon_start: 2,
            weapon_stop: 6,
            weapon_strength: 7,
            ..Default::default()
        };
        assert_eq!(p.to_args(Trigger::Both), vec!["trigger", "both", "weapon", "2", "6", "7"]);
    }

    #[test]
    fn off_args() {
        let p = TriggerParams::default();
        assert_eq!(p.to_args(Trigger::Left), vec!["trigger", "left", "off"]);
    }

    #[test]
    fn weapon_preset_writes_params() {
        let mut p = TriggerParams::default();
        WeaponPreset::Longsword.apply_to(&mut p);
        assert_eq!(
            (p.weapon_start, p.weapon_stop, p.weapon_strength),
            (3, 6, 6),
        );
    }

    #[test]
    fn bow_preset_writes_params() {
        let mut p = TriggerParams::default();
        BowPreset::Crossbow.apply_to(&mut p);
        assert_eq!(
            (p.bow_start, p.bow_stop, p.bow_strength, p.bow_snap),
            (1, 3, 8, 8),
        );
    }

    #[test]
    fn custom_preset_no_op() {
        let p0 = TriggerParams::default();
        let mut p = p0;
        WeaponPreset::Custom.apply_to(&mut p);
        assert_eq!(
            (p.weapon_start, p.weapon_stop, p.weapon_strength),
            (p0.weapon_start, p0.weapon_stop, p0.weapon_strength),
        );
    }
}

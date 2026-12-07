// Aim Assist's adapter to the game: feeds the rules in `crate::game::aimassist`
// (runtime.rs) the local player and the mobs, and turns the player's view to what
// they answer. Injected as `crate::game::aimassist_native`. Only the window's own
// Game aims (a server's Game does nothing).
use super::aimassist::{self as aa, EntityKind, EntityRow, PlayerInfo, Settings, Vec3};
use super::Game;

impl Game<'_> {
    fn aimassist_load(&self) -> Settings {
        Settings::load(&|key| self.native_setting(aa::ID, key))
    }

    /// `native_tick`'s HEAD: once a tick.
    pub(super) fn aimassist_tick(&mut self) {
        if !self.native_window()
            || !self.native_on(aa::ID)
            || !self.native_playing()
            || self.player.is_none()
            || self.spectator()
        {
            aa::reset();
            return;
        }
        let settings = self.aimassist_load();
        if !settings.enabled {
            aa::reset();
            return;
        }
        let Some(eye) = self.eye_position() else {
            return;
        };
        let player = PlayerInfo {
            eye: Vec3::new(eye[0] as f32, eye[1] as f32, eye[2] as f32),
            yaw: self.yaw,
            pitch: self.pitch,
        };
        let entities: Vec<EntityRow> = self
            .mobs
            .iter()
            .map(|mob| EntityRow {
                id: u64::from(mob.id),
                kind: if mob.kind.id.trim_start_matches("minecraft:") == "player" {
                    EntityKind::Player
                } else {
                    EntityKind::Mob
                },
                pos: Vec3::new(
                    mob.position.x as f32,
                    mob.position.y as f32,
                    mob.position.z as f32,
                ),
                eye_height: mob.kind.eye_height as f32,
                dead: mob.health <= 0.0 || mob.death_time > 0,
            })
            .collect();
        if let Some((yaw, pitch)) = aa::step(&settings, &player, &entities) {
            self.yaw = yaw;
            self.pitch = pitch;
        }
    }

    /// `native_key`'s HEAD: the attack button (left mouse) going down or up.
    pub(super) fn aimassist_key(&mut self, key: &str, pressed: bool) {
        if key == "key.mouse.left" {
            aa::set_attacking(pressed);
        }
    }

    /// Options > Mods' buttons for Aim Assist's page.
    pub(super) fn aimassist_settings_page(&self) -> Vec<String> {
        let s = self.aimassist_load();
        let on = |b: bool| if b { "ON" } else { "OFF" };
        vec![
            format!("Aim assist: {}", on(s.enabled)),
            format!("Target players: {}", on(s.target_players)),
            format!("Target mobs: {}", on(s.target_mobs)),
            format!("Mode: {}", s.mode.name()),
            format!("Priority: {}", s.priority.name()),
            format!("Aim at: {}", s.aim_point.name()),
            format!("Range: {} blocks", s.max_range),
            format!("Field of view: {} deg", s.fov),
            format!("Turn speed: {} deg/s", s.turn_speed),
            format!("Reaction delay: {} ms", s.reflex_ms),
            format!("Smoothing: {}%", s.smoothness),
            format!("Jitter: {}%", s.jitter),
        ]
    }

    /// A click on the page: the next value of that setting.
    pub(super) fn aimassist_settings_click(&self, button: usize) {
        let s = self.aimassist_load();
        let set = |key: &str, value: String| self.native_set_setting(aa::ID, key, &value);
        match button {
            0 => set("enabled", (!s.enabled).to_string()),
            1 => set("target_players", (!s.target_players).to_string()),
            2 => set("target_mobs", (!s.target_mobs).to_string()),
            3 => set("mode", (s.mode.next() as u8).to_string()),
            4 => set("priority", (s.priority.next() as u8).to_string()),
            5 => set("aim_point", (s.aim_point.next() as u8).to_string()),
            6 => set("max_range", aa::next_preset(&aa::RANGES, s.max_range).to_string()),
            7 => set("fov", aa::next_preset(&aa::FOVS, s.fov).to_string()),
            8 => set("turn_speed", aa::next_preset(&aa::TURNS, s.turn_speed).to_string()),
            9 => set("reflex_ms", aa::next_preset(&aa::REFLEXES, s.reflex_ms).to_string()),
            10 => set("smoothness", aa::next_preset(&aa::SMOOTHS, s.smoothness).to_string()),
            11 => set("jitter", aa::next_preset(&aa::JITTERS, s.jitter).to_string()),
            _ => {}
        }
    }
}

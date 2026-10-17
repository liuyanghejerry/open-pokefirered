//! Field-move banner settings. Defaults preserve the native frame sequence.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub toss_frames: i32,
    pub hold_frames: i32,
    pub mon_speed: i32,
    pub scroll_speed: i32,
    pub mon_stop_x: i32,
    pub mon_y: i32,
    pub outdoor_top: i32,
    pub outdoor_bottom: i32,
    pub outdoor_center: i32,
    pub open_x_speed: i32,
    pub open_y_speed: i32,
    pub close_y_speed: i32,
    pub indoor_top: i32,
    pub indoor_bottom: i32,
    pub banner_speed: i32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            toss_frames: 24,
            hold_frames: 30,
            mon_speed: 20,
            scroll_speed: 16,
            mon_stop_x: 120,
            mon_y: 80,
            outdoor_top: 40,
            outdoor_bottom: 120,
            outdoor_center: 80,
            open_x_speed: 16,
            open_y_speed: 2,
            close_y_speed: 6,
            indoor_top: 40,
            indoor_bottom: 120,
            banner_speed: 2,
        }
    }
}
impl Settings {
    pub fn valid(&self) -> bool {
        (0..=180).contains(&self.toss_frames)
            && (0..=300).contains(&self.hold_frames)
            && (1..=64).contains(&self.mon_speed)
            && (0..=64).contains(&self.scroll_speed)
            && (0..=176).contains(&self.mon_stop_x)
            && (0..=96).contains(&self.mon_y)
            && (0..=158).contains(&self.outdoor_top)
            && (1..=159).contains(&self.outdoor_bottom)
            && (0..=158).contains(&self.outdoor_center)
            && (1..=64).contains(&self.open_x_speed)
            && (1..=32).contains(&self.open_y_speed)
            && (1..=32).contains(&self.close_y_speed)
            && (0..=158).contains(&self.indoor_top)
            && (1..=159).contains(&self.indoor_bottom)
            && (1..=32).contains(&self.banner_speed)
            && self.outdoor_top <= self.outdoor_center
            && self.outdoor_center < self.outdoor_bottom
            && self.indoor_top < self.indoor_bottom
    }
}
#[cfg(feature = "studio-preview")]
static PREVIEW: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();

/// One immutable snapshot in a disposable preview process; never alters game assets.
#[cfg(feature = "studio-preview")]
pub fn configure_preview(value: Settings) -> Result<(), &'static str> {
    if !value.valid() {
        return Err("invalid field animation settings");
    }
    PREVIEW
        .set(value)
        .map_err(|_| "field animation already initialized")
}

pub fn settings() -> &'static Settings {
    #[cfg(feature = "studio-preview")]
    if let Some(value) = PREVIEW.get() {
        return value;
    }
    #[derive(serde::Deserialize)]
    struct File {
        settings: Settings,
    }
    static VALUE: std::sync::OnceLock<Settings> = std::sync::OnceLock::new();
    VALUE.get_or_init(|| {
        let parsed = serde_json::from_str::<File>(include_str!(
            "../../../assets/editor/field-animation.json"
        ));
        parsed
            .ok()
            .map(|f| f.settings)
            .filter(Settings::valid)
            .unwrap_or_default()
    })
}

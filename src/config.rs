pub struct Config {
    pub esp_box: bool,
    pub esp_distance: f32,
    pub esp_skeleton: bool,
    pub aim_fov: f32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            esp_box: true,
            esp_distance: 500.0,
            esp_skeleton: false,
            aim_fov: 90.0,
        }
    }
}

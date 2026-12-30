use super::choice::choices;
use serde::{Deserialize, Serialize};

choices!(Space { Reserve = "reserve", Float = "float", Hide = "hide" });

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BehaviorStyle {
    pub space: Space,
    pub hides_after: u32,
    pub moves: bool,
    pub middle_closes: bool,
    pub scroll_changes_sound: bool,
}

impl Default for BehaviorStyle {
    fn default() -> Self {
        Self {
            space: Space::Reserve,
            hides_after: 600,
            moves: true,
            middle_closes: false,
            scroll_changes_sound: true,
        }
    }
}

impl BehaviorStyle {
    pub fn repaired(mut self) -> Self {
        self.hides_after = self.hides_after.clamp(200, 3000);
        self
    }
}

//! Following the user's accessibility settings: the theme adapts to higher contrast and larger
//! text, and motion is cut short.

use super::*;

impl<M: 'static> Ui<M> {
    /// Follows `prefs`: the theme is adapted (see [`Theme::adapted`]), springs and transitions jump
    /// to their ends, keyframes hold their first pose, and effects hold still. Windows set this from
    /// the system's settings on their own; apps and tests can set it too.
    /// A theme whose `motion.still` is set holds still too, whatever the system says.
    pub fn set_preferences(&mut self, prefs: vui_core::Preferences) {
        if prefs == self.asked_prefs {
            return;
        }
        self.asked_prefs = prefs;
        let designed = (*self.core.env.designed).clone();
        self.set_theme(designed);
    }

    /// The settings followed: the system's, with motion held still when the theme asks.
    pub fn preferences(&self) -> vui_core::Preferences {
        self.core.env.prefs
    }
}

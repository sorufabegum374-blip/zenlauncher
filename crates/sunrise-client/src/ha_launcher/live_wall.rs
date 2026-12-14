//! The launcher's live wallpapers: a 15-second loop, drawn by the GPU.
//!
//! Two scenes ship — *Aurora* (teal and violet curtains over a starry sky) and
//! *Forge* (a furnace glow behind a dark ridge, with rising embers). Both are
//! evaluated per pixel by `hud.wgsl`'s live-wall shader: there is no video file to
//! download, no decoder to run, and no frame buffer to keep — the phone draws the
//! scene at its own resolution on every frame the launcher draws, so 1080p is the
//! screen and 60 fps is the launcher's frame rate. The loop is exact: the clock is
//! one turn of the circle per 15 s and every time term in the shader is a whole
//! multiple of it, so the frame at 15 s is the frame at 0 s.
//!
//! A phone that is tight on frame time can turn it off (the *None* choice), and the
//! launcher's reduced-motion setting (or "disable launcher animations") pauses the
//! clock: the scene still shows, standing still, on its opening frame.

use crate::ha_launcher::client::ui_theme::motion;

/// Seconds for one turn of the loop.
pub const PERIOD: f32 = 15.0;

/// Seconds a change of scene (or turning the wall on or off) takes to dissolve.
pub const FADE_SECONDS: f32 = 0.55;

/// Which scene the player chose, or none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LiveWall {
    /// No live wallpaper: the static backdrop (or the plain ground) shows.
    #[default]
    None,
    /// Teal and violet aurora curtains over a starry sky.
    Aurora,
    /// A furnace glow from the lower left and rising embers.
    Forge,
}

impl LiveWall {
    /// Every choice, in the order the settings row lists them.
    pub const ALL: [LiveWall; 3] = [LiveWall::None, LiveWall::Aurora, LiveWall::Forge];

    pub fn label(self) -> &'static str {
        match self {
            LiveWall::None => "None",
            LiveWall::Aurora => "Aurora Live",
            LiveWall::Forge => "Forge Live",
        }
    }

    /// The scene index the shader takes (the clock's `.y`): 0 aurora, 1 forge.
    pub fn scene(self) -> Option<f32> {
        match self {
            LiveWall::None => None,
            LiveWall::Aurora => Some(0.0),
            LiveWall::Forge => Some(1.0),
        }
    }
}

/// The clock of the loop: the phase in radians for the elapsed time, plus the two
/// fades the scene needs — in and out of the screen, and from one scene to the other.
///
/// `phase` advances by 2*pi per [`PERIOD`]; the shader's seams are whole multiples
/// of it. The change of scene is a dissolve (`scene` runs 0..1 through the shader's
/// `mix`), and turning the wall on or off is a fade of its alpha (`visible`), both
/// over [`FADE_SECONDS`].
#[derive(Clone, Debug)]
pub struct Clock {
    phase: f32,
    /// The scene the screen shows: 0 aurora .. 1 forge, between the two mid-dissolve.
    scene: f32,
    scene_from: f32,
    scene_to: f32,
    /// Dissolve progress, 0..1.
    blend: f32,
    /// Fade of the wall's alpha, 0..1, and where it is heading.
    visible: f32,
    fade_target: f32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            phase: 0.0,
            scene: 0.0,
            scene_from: 0.0,
            scene_to: 0.0,
            blend: 1.0,
            visible: 0.0,
            fade_target: 0.0,
        }
    }
}

impl Clock {
    /// Advance by `dt` seconds towards `choice`.
    pub fn tick(&mut self, dt: f32, choice: LiveWall) {
        let dt = dt.clamp(0.0, 0.1);
        let still = motion::reduced_motion();
        if !still {
            self.phase = (self.phase + dt * std::f32::consts::TAU / PERIOD) % std::f32::consts::TAU;
        }
        match choice.scene() {
            Some(scene) => {
                if (scene - self.scene_to).abs() > 0.01 {
                    // A new scene: dissolve from what is on the screen now towards it.
                    self.scene_from = self.scene;
                    self.scene_to = scene;
                    self.blend = 0.0;
                }
                self.fade_target = 1.0;
            }
            None => {
                self.fade_target = 0.0;
            }
        }
        // Reduced motion jumps instead of dissolving: no halfway picture, ever.
        let step = if still { 1.0 } else { dt / FADE_SECONDS };
        self.blend = (self.blend + step).min(1.0);
        self.scene = self.scene_from + (self.scene_to - self.scene_from) * self.blend;
        // Linear towards the target at one fade's length, in either direction.
        self.visible = (self.visible + (self.fade_target - self.visible).clamp(-step, step))
            .clamp(0.0, 1.0);
    }

    /// Whether the clock is still moving, so the launcher keeps drawing at its fast rate.
    /// True while the wall is up and moving, and while a fade-in or fade-out still has to
    /// finish (the frame after it finishes returns false).
    pub fn is_animating(&self, choice: LiveWall) -> bool {
        !motion::reduced_motion() && (choice.scene().is_some() || self.visible > 0.0)
    }

    /// `[phase, scene, aspect, fade]` for the live-wall vertices. `fade` is eased
    /// (`t*t*(3-2t)`) so the wall melts in and out rather than stepping at its ends.
    pub fn uniforms(&self, aspect: f32) -> [f32; 4] {
        let t = self.visible.clamp(0.0, 1.0);
        let fade = t * t * (3.0 - 2.0 * t);
        [self.phase, self.scene, aspect, fade]
    }

    /// How much of the wall is showing (0..1, eased as in [`Self::uniforms`]). While it
    /// is not zero the draw must not be skipped, even when the choice is already None.
    pub fn visible(&self) -> f32 {
        self.uniforms(1.0)[3]
    }

    /// The loop's place in radians (0..2pi, one turn per [`PERIOD`]). The settings tiles
    /// draw their strips at this phase, so they move with the wall behind them.
    pub fn phase(&self) -> f32 {
        self.phase
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, MutexGuard};

    // `motion::reduced_motion` is process-global. Keep these clock tests from racing one
    // another while the reduced-motion case temporarily changes it.
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn test_lock() -> MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    struct RestoreReducedMotion(bool);

    impl Drop for RestoreReducedMotion {
        fn drop(&mut self) {
            motion::set_reduced_motion(self.0);
        }
    }

    fn run(clock: &mut Clock, seconds: f32, choice: LiveWall) {
        let frame = 1.0 / 60.0;
        let mut t = 0.0;
        while t < seconds {
            clock.tick(frame, choice);
            t += frame;
        }
    }

    #[test]
    fn the_loop_turns_exactly_once_in_fifteen_seconds() {
        let _guard = test_lock();
        let mut c = Clock::default();
        run(&mut c, PERIOD, LiveWall::Aurora);
        // One full turn of the circle lands back at the start (a frame's rounding either side).
        assert!(
            c.phase < 0.05 || c.phase > std::f32::consts::TAU - 0.05,
            "phase wraps after 15 s: {}",
            c.phase
        );
        // Half a loop is halfway round.
        let mut half = Clock::default();
        run(&mut half, PERIOD / 2.0, LiveWall::Aurora);
        assert!((half.phase - std::f32::consts::PI).abs() < 0.05, "half way: {}", half.phase);
    }

    #[test]
    fn switching_scenes_dissolves_instead_of_cutting() {
        let _guard = test_lock();
        let mut c = Clock::default();
        run(&mut c, 1.0, LiveWall::Aurora);
        assert!(c.visible > 0.99, "aurora is fully in: {}", c.visible);
        assert_eq!(c.scene, 0.0);
        c.tick(0.05, LiveWall::Forge);
        c.tick(0.05, LiveWall::Forge);
        let mid = c.scene;
        assert!(mid > 0.0 && mid < 1.0, "mid-dissolve the shader mixes both: {mid}");
        run(&mut c, 1.0, LiveWall::Forge);
        assert!(c.scene > 0.999, "forge has taken over: {}", c.scene);
        assert!(c.visible > 0.99, "and stays fully in: {}", c.visible);
    }

    #[test]
    fn none_fades_the_wall_out_and_then_stops_asking_for_frames() {
        let _guard = test_lock();
        let mut c = Clock::default();
        run(&mut c, 1.0, LiveWall::Forge);
        assert!(c.is_animating(LiveWall::Forge), "a shown wall animates");
        // The frame right after None: the wall is still fading out, so frames are still
        // wanted — this is the bug a plain `choice.scene().is_some()` check would leave
        // behind (the wall frozen half faded on screen).
        c.tick(1.0 / 60.0, LiveWall::None);
        assert!(c.visible > 0.0 && c.visible < 1.0, "mid fade-out: {}", c.visible);
        assert!(c.is_animating(LiveWall::None), "the fade-out still draws");
        run(&mut c, 1.0, LiveWall::None);
        assert_eq!(c.visible, 0.0, "gone");
        assert!(!c.is_animating(LiveWall::None), "and idle once gone");
    }

    #[test]
    fn turning_the_wall_on_fades_it_in_from_nothing() {
        let _guard = test_lock();
        let mut c = Clock::default();
        c.tick(1.0 / 60.0, LiveWall::Aurora);
        assert!(c.visible > 0.0 && c.visible < 0.05, "starts almost invisible: {}", c.visible);
        assert!(c.is_animating(LiveWall::Aurora));
        run(&mut c, 1.0, LiveWall::Aurora);
        assert!(c.visible > 0.99);
    }

    #[test]
    fn reduced_motion_holds_a_still_picture_and_asks_for_no_frames() {
        let _guard = test_lock();
        let was_reduced = motion::reduced_motion();
        let _restore = RestoreReducedMotion(was_reduced);
        motion::set_reduced_motion(true);
        let mut c = Clock::default();
        run(&mut c, 2.0, LiveWall::Aurora);
        assert_eq!(c.phase, 0.0, "the clock is paused");
        assert_eq!(c.visible, 1.0, "but the scene is shown, in full");
        assert_eq!(c.scene, 0.0);
        assert!(!c.is_animating(LiveWall::Aurora), "a still picture needs no frames");
        // Switching scene under reduced motion cuts, it does not pass through the mix.
        c.tick(1.0 / 60.0, LiveWall::Forge);
        assert_eq!(c.scene, 1.0, "cut, not dissolved");
    }

    #[test]
    fn the_three_choices_are_none_aurora_forge() {
        let _guard = test_lock();
        assert_eq!(LiveWall::ALL, [LiveWall::None, LiveWall::Aurora, LiveWall::Forge]);
        assert_eq!(LiveWall::None.scene(), None);
        assert_eq!(LiveWall::Aurora.scene(), Some(0.0));
        assert_eq!(LiveWall::Forge.scene(), Some(1.0));
    }
}

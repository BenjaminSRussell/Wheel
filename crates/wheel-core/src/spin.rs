//! Spin physics / controller state machine (port of `src/controllers/SpinController.js`).
//! The frame loop and completion callback live in the JS shell; this struct is
//! stepped with [`SpinController::update`] and reports completion through
//! [`SpinController::take_completed`].

use crate::crypto::Rng;
use crate::math::{TWO_PI, deg_to_rad, normalize_angle_rad, rad_to_deg};
use crate::weighted::{angle_for_segment_index, pick_weighted_index};

#[derive(Debug, Clone, Copy)]
pub struct PhysicsConfig {
    pub friction: f64,
    pub initial_velocity_min: f64,
    pub initial_velocity_max: f64,
    pub max_velocity_min: f64,
    pub max_velocity_max: f64,
    pub acceleration_rate: f64,
    pub min_velocity_threshold: f64,
    pub position_threshold: f64,
    pub min_turns: f64,
    pub max_turns: f64,
}

pub const PHYSICS: PhysicsConfig = PhysicsConfig {
    friction: 0.96,
    initial_velocity_min: 2.0,
    initial_velocity_max: 5.0,
    max_velocity_min: 15.0,
    max_velocity_max: 25.0,
    acceleration_rate: 0.1,
    min_velocity_threshold: 0.01,
    position_threshold: 0.001,
    min_turns: 3.0,
    max_turns: 6.0,
};

#[derive(Debug, Clone)]
pub struct SpinController {
    pub friction: f64,
    pub current_angle: f64,
    pub angular_velocity: f64,
    pub is_spinning: bool,
    rotation_accumulated: f64,
    total_rotation_needed: f64,
    target_angle_absolute: f64,
    max_velocity: f64,
    acceleration_phase: bool,
    weights: Option<Vec<f64>>,
    pub last_target_index: Option<usize>,
    completed: Option<f64>,
}

impl SpinController {
    pub fn new(initial_angle: f64, friction: f64) -> Self {
        // Math.max(0, Math.min(1, x)): NaN stays NaN.
        let friction = if friction.is_nan() {
            friction
        } else {
            friction.clamp(0.0, 1.0)
        };
        Self {
            friction,
            current_angle: if initial_angle.is_finite() {
                initial_angle
            } else {
                0.0
            },
            angular_velocity: 0.0,
            is_spinning: false,
            rotation_accumulated: 0.0,
            total_rotation_needed: 0.0,
            target_angle_absolute: initial_angle,
            max_velocity: 0.0,
            acceleration_phase: true,
            weights: None,
            last_target_index: None,
            completed: None,
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(0.0, PHYSICS.friction)
    }

    pub fn is_accelerating(&self) -> bool {
        self.acceleration_phase
    }

    /// Per-segment weights; an empty slice clears them (uniform angle).
    pub fn set_segment_weights(&mut self, weights: &[f64]) {
        self.weights = (!weights.is_empty()).then(|| weights.to_vec());
    }

    /// Begin a spin. Returns `false` when one is already running. Random draws
    /// happen in the original order: final angle (1-2), initial velocity,
    /// extra turns, max velocity.
    pub fn start_spin(&mut self, rng: &mut impl Rng) -> bool {
        if self.is_spinning {
            return false;
        }
        let final_angle_deg = self.random_final_angle_deg(rng);
        let final_angle_rad = deg_to_rad(final_angle_deg);
        let initial_velocity = PHYSICS.initial_velocity_min
            + rng.next_f64() * (PHYSICS.initial_velocity_max - PHYSICS.initial_velocity_min);

        let current_normalized = normalize_angle_rad(self.current_angle);
        let mut delta = final_angle_rad - current_normalized;
        while delta <= 0.0 {
            delta += TWO_PI;
        }
        let extra_turns =
            PHYSICS.min_turns + (rng.next_f64() * (PHYSICS.max_turns - PHYSICS.min_turns)).floor();
        self.total_rotation_needed = delta + extra_turns * TWO_PI;
        self.target_angle_absolute = self.current_angle + self.total_rotation_needed;

        self.rotation_accumulated = 0.0;
        self.angular_velocity = initial_velocity;
        self.max_velocity = PHYSICS.max_velocity_min
            + rng.next_f64() * (PHYSICS.max_velocity_max - PHYSICS.max_velocity_min);
        self.acceleration_phase = true;
        self.is_spinning = true;
        self.completed = None;
        true
    }

    fn random_final_angle_deg(&mut self, rng: &mut impl Rng) -> f64 {
        if let Some(weights) = &self.weights {
            let index = pick_weighted_index(weights, rng).expect("weights are non-empty");
            self.last_target_index = Some(index);
            return rad_to_deg(angle_for_segment_index(
                index as f64,
                weights.len() as f64,
                rng,
            ));
        }
        self.last_target_index = None;
        rng.next_f64() * 360.0
    }

    /// Advance one frame; returns the current angle (radians).
    pub fn update(&mut self) -> f64 {
        if !self.is_spinning {
            return self.current_angle;
        }
        if self.acceleration_phase && self.angular_velocity < self.max_velocity {
            self.angular_velocity += PHYSICS.acceleration_rate;
            if self.angular_velocity >= self.max_velocity {
                self.acceleration_phase = false;
            }
        } else {
            self.angular_velocity *= self.friction;
        }
        self.current_angle += self.angular_velocity;
        self.rotation_accumulated += self.angular_velocity;

        let remaining = self.total_rotation_needed - self.rotation_accumulated;
        let velocity_low = self.angular_velocity.abs() < PHYSICS.min_velocity_threshold;
        let close_enough = remaining <= PHYSICS.position_threshold;
        if (remaining <= 0.0 && velocity_low) || (close_enough && velocity_low) {
            self.current_angle = self.target_angle_absolute;
            self.angular_velocity = 0.0;
            self.is_spinning = false;
            self.rotation_accumulated = self.total_rotation_needed;
            self.completed = Some(rad_to_deg(normalize_angle_rad(self.current_angle)));
        }
        self.current_angle
    }

    /// Final angle in degrees, once, after the spin that just finished.
    pub fn take_completed(&mut self) -> Option<f64> {
        self.completed.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{CryptoRng, SeededRng};
    use crate::wheel::current_segment;

    fn run(c: &mut SpinController) -> usize {
        let mut n = 0;
        while c.is_spinning && n < 100_000 {
            c.update();
            n += 1;
        }
        n
    }

    #[test]
    fn initial_state() {
        let c = SpinController::with_defaults();
        assert!(!c.is_spinning && c.angular_velocity == 0.0 && c.current_angle == 0.0);
    }

    #[test]
    fn clamps_friction_and_bad_angle() {
        assert_eq!(SpinController::new(0.0, -1.0).friction, 0.0);
        assert_eq!(SpinController::new(0.0, 2.0).friction, 1.0);
        assert_eq!(SpinController::new(f64::NAN, 0.5).current_angle, 0.0);
    }

    #[test]
    fn start_spin_rules() {
        let mut c = SpinController::with_defaults();
        assert!(c.start_spin(&mut CryptoRng));
        assert!(c.is_spinning);
        assert!(!c.start_spin(&mut CryptoRng));
        assert!(
            (PHYSICS.initial_velocity_min..=PHYSICS.initial_velocity_max)
                .contains(&c.angular_velocity)
        );
    }

    #[test]
    fn update_when_idle_returns_angle() {
        assert_eq!(SpinController::with_defaults().update(), 0.0);
    }

    #[test]
    fn accelerates_then_decelerates() {
        let mut c = SpinController::with_defaults();
        c.start_spin(&mut CryptoRng);
        let v0 = c.angular_velocity;
        c.update();
        assert!(c.angular_velocity > v0);
        while c.is_accelerating() {
            c.update();
        }
        let max = c.angular_velocity;
        c.update();
        assert!(c.angular_velocity < max);
    }

    #[test]
    fn eventually_stops_and_reports_completion_once() {
        let mut c = SpinController::with_defaults();
        c.start_spin(&mut CryptoRng);
        assert!(run(&mut c) < 10_000);
        assert!(!c.is_spinning);
        assert!(c.take_completed().is_some());
        assert!(c.take_completed().is_none());
    }

    #[test]
    fn lands_on_weighted_segment() {
        for seed in 0..20 {
            let mut c = SpinController::with_defaults();
            c.set_segment_weights(&[0.0, 1.0, 0.0, 0.0]);
            c.start_spin(&mut SeededRng::new(seed));
            assert_eq!(c.last_target_index, Some(1));
            run(&mut c);
            assert_eq!(current_segment(4, c.current_angle).0, 1);
        }
    }

    #[test]
    fn clearing_weights_resets_target_index() {
        let mut c = SpinController::with_defaults();
        c.set_segment_weights(&[1.0, 1.0]);
        c.start_spin(&mut SeededRng::new(1));
        assert!(c.last_target_index.is_some());
        run(&mut c);
        c.set_segment_weights(&[]);
        c.start_spin(&mut SeededRng::new(2));
        assert_eq!(c.last_target_index, None);
    }
}

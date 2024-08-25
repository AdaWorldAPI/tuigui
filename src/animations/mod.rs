macro_rules! custom_lerp_preset {
    ($preset: ident, $lerp: ident) => {
        pub fn $preset(end: crate::Transform, last_for_seconds: f64) -> CustomLerp {
            return CustomLerp::new(functions::$lerp, end, last_for_seconds);
        }
    };
}

custom_lerp_preset!(linear, lerp);
custom_lerp_preset!(smooth, lerp_smooth);

pub mod functions {
    pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
        return a + (b - a) * t;
    }

    pub fn lerp_smooth(a: f64, b: f64, t: f64) -> f64 {
        return lerp(a, b, t * t * (3.0 - 2.0 * t));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
/// Simple animation type that takes in a custom lerp function
/// where the 1st param is A, the 2nd param is B, and the 3rd param is T
pub struct CustomLerp {
    pub lerp: fn(f64, f64, f64) -> f64,
    pub end: crate::Transform,
    pub last_for_seconds: f64,
}

impl CustomLerp {
    pub fn new(lerp: fn(f64, f64, f64) -> f64, end: crate::Transform, last_for_seconds: f64) -> Self {
        Self {
            lerp,
            end,
            last_for_seconds,
        }
    }
}

impl crate::Animation for CustomLerp {
    fn animated_transform(&mut self, original_transform: crate::Transform, duration_seconds: f64) -> crate::Transform {
        let t: f64;

        if self.last_for_seconds == 0.0 {
            t = 0.0;
        } else {
            if duration_seconds <= self.last_for_seconds {
                t = (self.last_for_seconds - duration_seconds) / self.last_for_seconds;
            } else {
                t = 0.0;
            }
        }

        let new_pos_col = (self.lerp)(self.end.pos.col as f64, original_transform.pos.col as f64, t);
        let new_pos_row = (self.lerp)(self.end.pos.row as f64, original_transform.pos.row as f64, t);

        let new_size_cols = (self.lerp)(self.end.size.cols as f64, original_transform.size.cols as f64, t);
        let new_size_rows = (self.lerp)(self.end.size.rows as f64, original_transform.size.rows as f64, t);

        let new_pos = crate::Position::new(new_pos_col as u16, new_pos_row as u16);
        let new_size = crate::Size::new(new_size_cols as u16, new_size_rows as u16);

        let new_transform = crate::Transform::new(new_pos, new_size);

        return new_transform;
    }

    fn is_done(&self, duration_seconds: f64) -> bool {
        return duration_seconds >= self.last_for_seconds;
    }
}

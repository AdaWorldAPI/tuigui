use super::functions;

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
/// Simple animation type that takes in a custom lerp function
/// where the 1st param is A, the 2nd param is B, and the 3rd param is T
pub struct QuadraticBezier {
    pub control: crate::Transform,
    pub end: crate::Transform,
    pub last_for_seconds: f64,
}

impl QuadraticBezier {
    pub fn new(
        control: crate::Transform,
        end: crate::Transform,
        last_for_seconds: f64,
    ) -> Self {
        Self {
            end,
            control,
            last_for_seconds,
        }
    }
}

impl crate::Animation for QuadraticBezier {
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

        return self.end.apply_quadratic_bezier(
            self.control,
            original_transform,
            t,
            functions::quadratic_bezier,
        );
    }

    fn is_done(&self, duration_seconds: f64) -> bool {
        return duration_seconds >= self.last_for_seconds;
    }
}

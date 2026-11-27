use crate::BorderField;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FreeSection {
    pub center: [f64; 2],
    pub size: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Pressed,
    Dragging,
    Returning,
}

#[derive(Default)]
pub struct SectionDrag {
    pub free: Vec<Option<FreeSection>>,
    press: Option<Press>,
    homes: Vec<Option<FreeSection>>,
    returning: Vec<bool>,
}

struct Press {
    index: usize,
    pointer: [f64; 2],
    origin: FreeSection,
    moved: bool,
}

impl SectionDrag {
    pub fn new(count: usize) -> Self {
        Self {
            free: vec![None; count],
            press: None,
            homes: vec![None; count],
            returning: vec![false; count],
        }
    }

    pub fn phase(&self) -> Phase {
        match self.press.as_ref() {
            None if self.is_returning() => Phase::Returning,
            None => Phase::Idle,
            Some(press) if press.moved => Phase::Dragging,
            Some(_) => Phase::Pressed,
        }
    }

    pub fn press(&mut self, index: usize, pointer: [f64; 2], origin: FreeSection) {
        if self.free[index].is_none() {
            self.homes[index] = Some(origin);
        }
        self.returning[index] = false;
        self.press = Some(Press {
            index,
            pointer,
            origin,
            moved: false,
        });
    }

    pub fn move_to(&mut self, pointer: [f64; 2], dead_zone: f64) -> bool {
        let Some(press) = &mut self.press else {
            return false;
        };
        let delta = [pointer[0] - press.pointer[0], pointer[1] - press.pointer[1]];
        if !press.moved && delta[0].hypot(delta[1]) <= dead_zone {
            return false;
        }
        press.moved = true;
        let pose = FreeSection {
            center: [
                press.origin.center[0] + delta[0],
                press.origin.center[1] + delta[1],
            ],
            size: press.origin.size,
        };
        let changed = self.free[press.index] != Some(pose);
        self.free[press.index] = Some(pose);
        changed
    }

    pub fn release(&mut self, snap_distance: f64) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        if let (Some(pose), Some(home)) = (self.free[press.index], self.homes[press.index]) {
            if (pose.center[0] - home.center[0]).hypot(pose.center[1] - home.center[1])
                <= snap_distance
            {
                self.returning[press.index] = true;
            }
        }
        press.moved || self.returning[press.index]
    }

    pub fn cancel(&mut self) -> bool {
        let Some(press) = self.press.take() else {
            return false;
        };
        self.returning[press.index] = self.free[press.index].is_some();
        self.returning[press.index]
    }

    pub fn is_returning(&self) -> bool {
        self.returning.iter().any(|active| *active)
    }
    pub fn return_home(&mut self, index: usize) {
        if self.free.get(index).is_some_and(Option::is_some) && self.homes[index].is_some() {
            self.returning[index] = true;
            if self.press.as_ref().is_some_and(|p| p.index == index) {
                self.press = None;
            }
        }
    }
    pub fn reset(&mut self, index: usize) {
        self.free[index] = None;
        self.homes[index] = None;
        self.returning[index] = false;
        if self.press.as_ref().is_some_and(|p| p.index == index) {
            self.press = None;
        }
    }

    /// Mockup decay: 90% of the distance in approximately 150 ms. Stop
    /// scheduling frames once the same 0.4 DIP L1 threshold is reached.
    pub fn advance(&mut self, dt: f64) -> bool {
        let mut changed = false;
        let decay = 0.78_f64.powf(60. * dt.max(0.));
        for index in 0..self.free.len() {
            if !self.returning[index] {
                continue;
            }
            let home = self.homes[index].expect("return has home");
            let pose = self.free[index].as_mut().expect("return has free pose");
            let old = *pose;
            for axis in 0..2 {
                pose.center[axis] =
                    home.center[axis] + (pose.center[axis] - home.center[axis]) * decay;
            }
            changed |= *pose != old;
            if (pose.center[0] - home.center[0]).abs() + (pose.center[1] - home.center[1]).abs()
                < 0.4
            {
                self.free[index] = None;
                self.returning[index] = false;
                changed = true;
            }
        }
        changed
    }
    pub fn ignores_push(&self, index: usize) -> bool {
        self.free[index].is_some()
    }

    pub fn apply(&self, mut field: BorderField) -> Result<BorderField, &'static str> {
        for (index, pose) in self.free.iter().enumerate() {
            if let Some(pose) = pose {
                field = field.with_free_section(index, pose.center, pose.size)?;
            }
        }
        Ok(field)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn press_dead_zone_drag_release_and_redrag() {
        let origin = FreeSection {
            center: [100., 50.],
            size: [80., 60.],
        };
        let mut drag = SectionDrag::new(1);
        assert_eq!(drag.phase(), Phase::Idle);
        drag.press(0, [110., 55.], origin);
        assert_eq!(drag.phase(), Phase::Pressed);
        assert!(!drag.move_to([116., 55.], 6.));
        assert_eq!(drag.free[0], None);
        assert!(!drag.release(20.));
        drag.press(0, [110., 55.], origin);
        assert!(drag.move_to([117., 55.], 6.));
        assert_eq!(drag.phase(), Phase::Dragging);
        assert_eq!(drag.free[0].unwrap().center, [107., 50.]);
        drag.move_to([210., 155.], 6.);
        assert_eq!(drag.free[0].unwrap().center, [200., 150.]);
        assert!(drag.release(20.));
        assert_eq!(drag.phase(), Phase::Idle);
        let dropped = drag.free[0].unwrap();
        drag.press(0, [200., 150.], dropped);
        drag.move_to([220., 170.], 6.);
        assert!(drag.cancel());
        assert_eq!(drag.phase(), Phase::Returning);
        for _ in 0..60 {
            drag.advance(1. / 60.);
        }
        assert_eq!(drag.free[0], None);
        assert_eq!(drag.phase(), Phase::Idle);
        assert!(!drag.cancel());
    }
}

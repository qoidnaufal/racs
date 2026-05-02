pub mod stage1;
pub mod stage2;
pub mod stage3;
pub mod post_eq;

pub(crate) const VE: f64 = 405.0;
pub(crate) const VC: f64 = 410.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    Rhythm1 = 0,
    Rhythm2 = 1,
    Lead = 2,
}

impl Channel {
    #[inline(always)]
    pub fn is_lead_channel(self) -> bool {
        matches!(self, Self::Lead)
    }

    #[inline(always)]
    pub fn is_rhythm1_channel(self) -> bool {
        matches!(self, Self::Rhythm1)
    }

    #[inline(always)]
    pub fn is_rhythm2_channel(self) -> bool {
        matches!(self, Self::Rhythm2)
    }
}

impl From<f64> for Channel {
    fn from(value: f64) -> Self {
        match value {
            0.0 => Self::Rhythm1,
            1.0 => Self::Rhythm2,
            2.0 => Self::Lead,
            _ => unreachable!()
        }
    }
}

impl From<f32> for Channel {
    fn from(value: f32) -> Self {
        match value {
            0.0 => Self::Rhythm1,
            1.0 => Self::Rhythm2,
            2.0 => Self::Lead,
            _ => unreachable!()
        }
    }
}

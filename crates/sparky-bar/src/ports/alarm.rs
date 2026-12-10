#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ring {
    pub title: String,
    pub body: String,
    pub sound: bool,
}

pub trait Alarm: Send + Sync {
    fn ring(&self, ring: Ring);
}

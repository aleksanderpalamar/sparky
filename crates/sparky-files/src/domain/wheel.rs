#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Carry(f32);

impl Carry {
    pub fn take(&mut self, rows: f32) -> isize {
        if self.0 * rows < 0.0 {
            self.0 = 0.0;
        }
        self.0 += rows;
        let whole = self.0.trunc();
        self.0 -= whole;
        whole as isize
    }
}

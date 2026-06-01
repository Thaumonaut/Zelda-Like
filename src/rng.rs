//! Minimum-viable PCG-XSH-RR. Fast, deterministic, no deps.

pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub fn new(seed: u64) -> Self {
        let mut r = Self {
            state: 0,
            inc: (seed << 1) | 1,
        };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.inc);
        let xs = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xs.rotate_right(rot)
    }

    /// Uniform in [low, high). Caller ensures low < high.
    pub fn gen_range(&mut self, low: u32, high: u32) -> u32 {
        low + self.next_u32() % (high - low)
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.gen_range(0, items.len() as u32) as usize]
    }
}

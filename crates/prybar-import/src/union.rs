/// Which items belong together (a union-find).
pub struct Union(Vec<u32>);

impl Union {
    pub fn new(count: usize) -> Self {
        Union((0..count as u32).collect())
    }

    /// The one that stands for the group of `i`.
    pub fn of(&mut self, mut i: u32) -> u32 {
        while self.0[i as usize] != i {
            // Halving the path keeps later searches short.
            let up = self.0[self.0[i as usize] as usize];
            self.0[i as usize] = up;
            i = up;
        }
        i
    }

    pub fn join(&mut self, a: u32, b: u32) {
        let (a, b) = (self.of(a), self.of(b));
        self.0[a.max(b) as usize] = a.min(b);
    }
}

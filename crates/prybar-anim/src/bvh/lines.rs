use crate::Error;

/// Past any place in a file that is not broken.
const FAR: f32 = 1e6;

/// The lines of a file that say something, with their numbers.
pub struct Lines<'a> {
    all: Box<dyn Iterator<Item = (usize, &'a str)> + 'a>,
    /// The line read last, for errors.
    now: usize,
}

impl<'a> Lines<'a> {
    pub fn new(text: &'a str) -> Self {
        let whole = text.lines().enumerate().map(|(i, l)| (i + 1, l.trim()));
        // Some write the brace behind the name.
        let split = whole.flat_map(|(i, l)| match l.strip_suffix('{') {
            Some(name) => [(i, name.trim()), (i, "{")],
            None => [(i, l), (i, "")],
        });
        Lines {
            all: Box::new(split.filter(|l| !l.1.is_empty())),
            now: 0,
        }
    }

    /// The next one, which must be there.
    pub fn next(&mut self, want: &str) -> Result<&'a str, Error> {
        let Some((at, line)) = self.all.next() else {
            return Err(self.broken(&format!("the file ends where {want} should be")));
        };
        self.now = at;
        Ok(line)
    }

    /// No word of the file is told: it may be another file than meant.
    pub fn broken(&self, why: &str) -> Error {
        Error::spec("base.bvh", format!("line {}: {why}", self.now))
    }

    pub fn number(&self, word: &str) -> Result<f32, Error> {
        let n = word.parse::<f32>().ok().filter(|n| n.abs() <= FAR);
        n.ok_or_else(|| self.broken("a number is broken or too large"))
    }
}

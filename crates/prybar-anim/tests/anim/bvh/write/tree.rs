use super::Skeleton;

impl Skeleton {
    fn below(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.joints.len()).filter(move |&j| self.joints[j].1 == Some(i))
    }

    /// Joint `i` and all below it, as a file has them.
    pub fn nested(&self, i: usize) -> Vec<usize> {
        let below = self.below(i).flat_map(|j| self.nested(j));
        std::iter::once(i).chain(below).collect()
    }

    pub fn joint(&self, i: usize, out: &mut String) {
        let (name, parent, at) = &self.joints[i];
        let (kind, moves) = match parent {
            None => ("ROOT", "6 Xposition Yposition Zposition"),
            Some(_) => ("JOINT", "3"),
        };
        *out += &format!(
            "{kind} {name}\n{{\nOFFSET {} {} {}\nCHANNELS {moves}",
            at.x, at.y, at.z
        );
        for axis in self.order.chars() {
            *out += &format!(" {axis}rotation");
        }
        out.push('\n');
        if self.below(i).next().is_none() {
            *out += "End Site\n{\nOFFSET 0 1 0\n}\n";
        }
        for j in self.below(i).collect::<Vec<_>>() {
            self.joint(j, out);
        }
        *out += "}\n";
    }
}

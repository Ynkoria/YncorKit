use crate::{Misfit, Mod, Step};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Branch {
    First,
    Second,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Path {
    pub parents: Vec<(usize, Branch)>,
    pub index: usize,
}

impl Path {
    pub fn inside(&self, branch: Branch) -> Self {
        let mut parents = self.parents.clone();
        parents.push((self.index, branch));
        Self { parents, index: 0 }
    }

    pub fn next(&self) -> Self {
        Self { index: self.index + 1, ..self.clone() }
    }

    fn after_removing(&self, removed: &Self) -> Option<Self> {
        let depth = removed.parents.len();
        let mut path = self.clone();
        if !path.parents.starts_with(&removed.parents) {
            return Some(path);
        }
        let place = match path.parents.get_mut(depth) {
            Some((place, _)) if *place == removed.index => return None,
            Some((place, _)) => place,
            None => &mut path.index,
        };
        if *place > removed.index {
            *place -= 1;
        }
        Some(path)
    }
}

impl Mod {
    fn list(&mut self, parents: &[(usize, Branch)]) -> Option<&mut Vec<Step>> {
        parents.iter().try_fold(&mut self.steps, |list, (index, branch)| {
            match (list.get_mut(*index)?, branch) {
                (Step::If { then, .. }, Branch::First) => Some(then),
                (Step::If { otherwise, .. }, Branch::Second) => Some(otherwise),
                (Step::Repeat { steps, .. }, Branch::First) => Some(steps),
                _ => None,
            }
        })
    }

    pub fn step_mut(&mut self, path: &Path) -> Option<&mut Step> {
        self.list(&path.parents)?.get_mut(path.index)
    }

    pub fn step(&self, path: &Path) -> Option<&Step> {
        let mut list = &self.steps;
        for (index, branch) in &path.parents {
            let lists = list.get(*index)?.lists();
            list = lists.get(usize::from(*branch == Branch::Second)).copied()?;
        }
        list.get(path.index)
    }

    pub fn insert(&self, path: &Path, step: Step) -> Result<Self, Misfit> {
        let mut changed = self.clone();
        let list = changed.list(&path.parents).ok_or(Misfit::NoPlace)?;
        list.insert(path.index.min(list.len()), step);
        changed.check()?;
        Ok(changed)
    }

    pub fn remove(&self, path: &Path) -> Option<Self> {
        let mut changed = self.clone();
        let list = changed.list(&path.parents)?;
        if path.index >= list.len() {
            return None;
        }
        list.remove(path.index);
        Some(changed)
    }

    pub fn transfer(&self, from: &Path, to: &Path) -> Result<(Self, Path), Misfit> {
        let step = self.step(from).cloned().ok_or(Misfit::NoPlace)?;
        let to = to.after_removing(from).ok_or(Misfit::InsideItself)?;
        let without = self.remove(from).ok_or(Misfit::NoPlace)?;
        Ok((without.insert(&to, step)?, to))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Start;

    fn wait(minutes: u32) -> Step {
        Step::Wait { minutes }
    }

    fn sample() -> Mod {
        let steps = vec![wait(1), Step::Repeat { times: 2, steps: vec![wait(2), wait(3)] }, wait(4)];
        Mod { name: String::new(), start: Start::Wheel, steps }
    }

    fn at(parents: &[usize], index: usize) -> Path {
        Path { parents: parents.iter().map(|place| (*place, Branch::First)).collect(), index }
    }

    #[test]
    fn a_step_moves_into_and_out_of_another() {
        let moved = sample().transfer(&at(&[], 0), &at(&[1], 1));
        let (moved, place) = moved.ok().unwrap_or((sample(), at(&[], 9)));
        assert_eq!(place, at(&[0], 1));
        assert_eq!(moved.step(&place), Some(&wait(1)));
        assert_eq!(moved.steps.len(), 2);
        let back = moved.transfer(&place, &at(&[], 0)).map(|(back, _)| back);
        assert_eq!(back, Ok(sample()));
    }

    #[test]
    fn a_step_moves_along_its_own_list() {
        let down = sample().transfer(&at(&[1], 0), &at(&[1], 2)).map(|(_, place)| place);
        assert_eq!(down, Ok(at(&[1], 1)));
        let up = sample().transfer(&at(&[1], 1), &at(&[1], 0)).map(|(_, place)| place);
        assert_eq!(up, Ok(at(&[1], 0)));
    }

    #[test]
    fn a_step_cannot_go_into_itself_or_nowhere() {
        let into_itself = sample().transfer(&at(&[], 1), &at(&[1], 0));
        assert_eq!(into_itself.err(), Some(Misfit::InsideItself));
        assert_eq!(sample().insert(&at(&[0], 0), wait(9)).err(), Some(Misfit::NoPlace));
        assert_eq!(sample().remove(&at(&[], 7)), None);
    }
}

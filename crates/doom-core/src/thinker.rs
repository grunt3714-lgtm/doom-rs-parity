//! The list of everything that acts on its own (`p_tick.c`).

use crate::{
    ceilings::Ceiling,
    floors::Floor,
    mobj::Mobj,
    plats::Plat,
    spec::{Door, FireFlicker, Glow, LightFlash, Strobe},
};
use std::{
    collections::BTreeMap,
    ops::{Bound, Index, IndexMut},
};

/// Names a thinker. Numbers are not used again within a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThinkerId(u32);

/// `thinker_t`: the kind stands for the original's function pointer.
#[derive(Debug, Clone)]
pub enum Thinker {
    Mobj(Box<Mobj>),
    LightFlash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    FireFlicker(FireFlicker),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Ceiling(Ceiling),
    /// It is gone, but keeps its place until its next turn.
    Removed,
}

/// All thinkers, oldest first, which is the order they act in.
#[derive(Debug, Clone, Default)]
pub struct Thinkers {
    list: BTreeMap<ThinkerId, Thinker>,
    next: u32,
    /// The things that were removed, as they were then. Others still point to
    /// them: a monster to its victim, a missile to who fired it, a dead player
    /// to the killer. The original goes on reading them there, in memory that
    /// is free but almost always unchanged.
    gone: BTreeMap<ThinkerId, Box<Mobj>>,
}

impl Thinkers {
    /// `P_AddThinker`
    pub fn add(&mut self, thinker: Thinker) -> ThinkerId {
        let id = ThinkerId(self.next);
        self.next += 1;
        self.list.insert(id, thinker);
        id
    }

    /// `P_RemoveThinker`. For a thing use `Game::remove_mobj`.
    pub fn remove(&mut self, id: ThinkerId) {
        if let Some(thinker) = self.list.get_mut(&id) {
            if let Thinker::Mobj(mobj) = std::mem::replace(thinker, Thinker::Removed) {
                self.gone.insert(id, mobj);
            }
        }
    }

    /// A thing of an earlier level that somebody still points to.
    pub(crate) fn add_gone(&mut self, mobj: Mobj) -> ThinkerId {
        let id = ThinkerId(self.next);
        self.next += 1;
        self.gone.insert(id, Box::new(mobj));
        id
    }

    /// Takes a removed thinker off the list.
    pub(crate) fn free(&mut self, id: ThinkerId) {
        self.list.remove(&id);
    }

    pub(crate) fn first(&self) -> Option<ThinkerId> {
        self.list.keys().next().copied()
    }

    /// The thinker that follows `id`, which may be off the list already.
    pub(crate) fn after(&self, id: ThinkerId) -> Option<ThinkerId> {
        let after = (Bound::Excluded(id), Bound::Unbounded);
        self.list.range(after).next().map(|(&id, _)| id)
    }

    pub(crate) fn get_mut(&mut self, id: ThinkerId) -> Option<&mut Thinker> {
        self.list.get_mut(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (ThinkerId, &Thinker)> {
        self.list.iter().map(|(&id, t)| (id, t))
    }

    /// The things among the thinkers.
    pub fn mobjs(&self) -> impl Iterator<Item = &Mobj> {
        self.list.values().filter_map(|t| match t {
            Thinker::Mobj(m) => Some(&**m),
            _ => None,
        })
    }

    /// A thing, unless it was removed.
    pub fn mobj(&self, id: ThinkerId) -> Option<&Mobj> {
        match self.list.get(&id) {
            Some(Thinker::Mobj(m)) => Some(m),
            _ => None,
        }
    }

    pub fn mobj_mut(&mut self, id: ThinkerId) -> Option<&mut Mobj> {
        match self.list.get_mut(&id) {
            Some(Thinker::Mobj(m)) => Some(m),
            _ => None,
        }
    }
}

/// A thing, or what is left of it if it was removed.
impl Index<ThinkerId> for Thinkers {
    type Output = Mobj;

    fn index(&self, id: ThinkerId) -> &Mobj {
        self.mobj(id).or_else(|| self.gone.get(&id).map(|m| &**m)).expect("it is a thing")
    }
}

impl IndexMut<ThinkerId> for Thinkers {
    fn index_mut(&mut self, id: ThinkerId) -> &mut Mobj {
        match self.list.get_mut(&id) {
            Some(Thinker::Mobj(m)) => m,
            _ => self.gone.get_mut(&id).expect("it is a thing"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removed_thinker_keeps_its_place_until_it_is_freed() {
        let mut t = Thinkers::default();
        let ids = [(); 3].map(|()| t.add(Thinker::Mobj(Box::default())));
        t.remove(ids[1]);
        assert_eq!((t.iter().count(), t.mobjs().count()), (3, 2));
        assert!(t.mobj(ids[1]).is_none());
        // Who still knows it finds it as it was.
        t[ids[1]].health = 7;
        assert_eq!(t[ids[1]].health, 7);
        assert_eq!((t.first(), t.after(ids[0])), (Some(ids[0]), Some(ids[1])));
        t.free(ids[1]);
        assert_eq!((t.after(ids[1]), t.after(ids[2])), (Some(ids[2]), None));
    }
}

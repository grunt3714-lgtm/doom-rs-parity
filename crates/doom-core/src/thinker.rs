//! The list of everything that acts on its own (`p_tick.c`).

use crate::{
    mobj::Mobj,
    spec::{Door, FireFlicker, Glow, LightFlash, Strobe},
};
use std::collections::BTreeMap;

/// Names a thinker. Numbers are not used again within a level, so the id of a
/// removed thinker finds nothing.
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
}

/// All thinkers, oldest first, which is the order they act in.
#[derive(Debug, Clone, Default)]
pub struct Thinkers {
    list: BTreeMap<ThinkerId, Thinker>,
    next: u32,
}

impl Thinkers {
    /// `P_AddThinker`
    pub fn add(&mut self, thinker: Thinker) -> ThinkerId {
        let id = ThinkerId(self.next);
        self.next += 1;
        self.list.insert(id, thinker);
        id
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

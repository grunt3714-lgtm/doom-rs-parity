//! The definitions a game runs with: the original's tables, changed by the
//! DEHACKED patch inside the game data if it has one. Also mode `tables`.

use crate::{
    case::Case,
    deh,
    info::{MobjInfo, State, MOBJINFO, NUMMOBJTYPES, NUMSTATES, STATES},
    items::{WeaponInfo, CLIPAMMO, MAXAMMO, NUMAMMO, NUMWEAPONS, WEAPONINFO},
    sounds::{SfxInfo, NUMSFX, S_SFX},
    wad::Wad,
    Failure, LoadWad,
};
use std::fmt::Write;

/// Everything a patch can change.
#[derive(Debug, Clone)]
pub struct Defs {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: [WeaponInfo; NUMWEAPONS],
    pub sfx: Vec<SfxInfo>,
    pub maxammo: [i32; NUMAMMO],
    pub clipammo: [i32; NUMAMMO],
    pub misc: deh::Misc,
    pub cheats: deh::Cheats,
    pub strings: deh::Strings,
}

impl Default for Defs {
    /// The tables as they are in the source.
    fn default() -> Defs {
        Defs {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO,
            sfx: S_SFX.to_vec(),
            maxammo: MAXAMMO,
            clipammo: CLIPAMMO,
            misc: deh::Misc::default(),
            cheats: deh::Cheats::default(),
            strings: deh::Strings::default(),
        }
    }
}

impl Defs {
    /// The tables for this game data (`LoadIwadDeh`). Only Freedoom's patch is
    /// read, and an error in it ends the reading, not the game.
    pub fn for_wad(wad: &Wad) -> Result<Defs, String> {
        let mut defs = Defs::default();
        if wad.check_num_for_name("FREEDOOM").is_some() {
            if let Some(n) = wad.check_num_for_name("DEHACKED") {
                let _ = deh::apply(&mut defs, wad.lump(n)?.bytes());
            }
        }
        Ok(defs)
    }
}

/// Mode `tables`: `probe_tables` in `ref/headless/main.c`.
pub(crate) fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let defs = Defs::for_wad(&wad).map_err(Failure::Bad)?;
    let mut out = String::new();
    for line in &case.lines {
        probe(&defs, line, &mut out).map_err(|e| Failure::Bad(format!("{line}: {e}")))?;
    }
    out.push_str("END ok\n");
    Ok(out)
}

fn probe(defs: &Defs, line: &str, out: &mut String) -> Result<(), String> {
    let mut words = line.split_whitespace();
    let (Some(word), Some(n)) = (words.next(), words.next()) else {
        return Ok(());
    };
    let n = || n.parse::<usize>().map_err(|_| "not a table index");
    let (n, fields) = match word {
        "state" => {
            let n = n()? % NUMSTATES;
            let s = &defs.states[n];
            let action = i32::from(s.action.is_some());
            let f = [
                s.sprite,
                s.frame,
                s.tics,
                s.nextstate,
                action,
                s.misc1,
                s.misc2,
            ];
            (n, f.to_vec())
        }
        "mobj" => {
            let n = n()? % NUMMOBJTYPES;
            let m = &defs.mobjinfo[n];
            let f = [
                m.doomednum,
                m.spawnstate,
                m.spawnhealth,
                m.seestate,
                m.seesound,
                m.reactiontime,
                m.attacksound,
                m.painstate,
                m.painchance,
                m.painsound,
                m.meleestate,
                m.missilestate,
                m.deathstate,
                m.xdeathstate,
                m.deathsound,
                m.speed,
                m.radius,
                m.height,
                m.mass,
                m.damage,
                m.activesound,
                m.flags,
                m.raisestate,
            ];
            (n, f.to_vec())
        }
        "weapon" => {
            let n = n()? % NUMWEAPONS;
            let w = &defs.weaponinfo[n];
            let f = [
                w.ammo,
                w.upstate,
                w.downstate,
                w.readystate,
                w.atkstate,
                w.flashstate,
            ];
            (n, f.to_vec())
        }
        "sfx" => {
            let n = n()? % (NUMSFX - 1) + 1;
            let s = &defs.sfx[n];
            let (name, p, pitch, v) = (s.name, s.priority, s.pitch, s.volume);
            let _ = writeln!(out, "sfx {n} {name} {p} {pitch} {v}");
            return Ok(());
        }
        "ammo" => {
            let n = n()? % NUMAMMO;
            (n, vec![defs.maxammo[n], defs.clipammo[n]])
        }
        _ => return Ok(()),
    };
    let _ = write!(out, "{word} {n}");
    for f in fields {
        let _ = write!(out, " {f}");
    }
    out.push('\n');
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_is_read_only_from_freedoom() {
        let patch = b"Patch File for DeHackEd v3.0\n\nAmmo 0\nMax ammo = 7\n";
        let wad = |marker: &[u8; 8]| {
            let mut f = b"IWAD".to_vec();
            f.extend(2i32.to_le_bytes());
            f.extend((12 + patch.len() as i32).to_le_bytes());
            f.extend(patch);
            f.extend(12i32.to_le_bytes());
            f.extend((patch.len() as i32).to_le_bytes());
            f.extend(b"DEHACKED");
            f.extend([0; 8]);
            f.extend(marker);
            Wad::new(f).unwrap()
        };
        assert_eq!(Defs::for_wad(&wad(b"FREEDOOM")).unwrap().maxammo[0], 7);
        assert_eq!(Defs::for_wad(&wad(b"SOMEDOOM")).unwrap().maxammo[0], 200);
    }

    #[test]
    fn probes_wrap_and_print_every_field() {
        let mut out = String::new();
        let d = Defs::default();
        for l in ["iwad doom1", "state 967", "weapon 10", "sfx 0", "sfx 85", "ammo 5"] {
            probe(&d, l, &mut out).unwrap();
        }
        assert_eq!(
            out,
            "state 0 0 0 -1 0 0 0 0\nweapon 1 0 12 11 10 13 17\nsfx 1 pistol 64 -1 -1\n\
             sfx 86 chgun 64 150 0\nammo 1 50 4\n"
        );
    }
}

//! Mode `map`: a level as it is when it starts (`probe_map` in
//! `ref/headless/main.c`).

use crate::{case::Case, fnv, game::Game, stop::Stop, wad::Wad, Failure, LoadWad};
use std::fmt::{self, Write};

pub fn run(case: &Case, load: LoadWad) -> Result<String, Failure> {
    let iwad = case
        .first("iwad")
        .ok_or_else(|| Failure::Bad("the case names no iwad".into()))?;
    let wad = load(iwad).and_then(Wad::new).map_err(Failure::Bad)?;
    let mut out = String::new();
    // From here on an error is one that stops the original, too.
    let end = match probe_all(wad, case, &mut out) {
        Ok(()) => "END ok\n",
        Err(Stop::Unported(what)) => return Err(Failure::Unported(what)),
        Err(_) => "END error\n",
    };
    out.push_str(end);
    Ok(out)
}

fn probe_all(wad: Wad, case: &Case, out: &mut String) -> Result<(), Stop> {
    let mut game = Game::new(wad)?;
    for line in &case.lines {
        let Some(numbers) = line.strip_prefix("map ") else {
            continue;
        };
        let numbers: Vec<i32> = numbers.split_whitespace().flat_map(str::parse).collect();
        if let [episode, map, skill] = numbers[..] {
            game.init_new(skill, episode, map)?;
            let _ = writeln!(out, "map {episode} {map} {skill}");
            let _ = print(&game, out);
        }
    }
    Ok(())
}

/// The hash of rows of numbers, each written as a line of text.
fn hash<const N: usize>(rows: impl Iterator<Item = [i64; N]>) -> u64 {
    let mut text = String::new();
    rows.fold(fnv::INIT, |h, row| {
        text.clear();
        for (i, n) in row.iter().enumerate() {
            let _ = write!(text, "{}{n}", if i == 0 { "" } else { " " });
        }
        text.push('\n');
        fnv::fnv(h, text.as_bytes())
    })
}

fn print(game: &Game, out: &mut String) -> fmt::Result {
    let level = &game.level;
    let mut array = |name: &str, len: usize, hash: u64| writeln!(out, "{name} {len} {hash:016x}");

    let rows = level.vertexes.iter().map(|v| [v.x, v.y].map(i64::from));
    array("vertexes", level.vertexes.len(), hash(rows))?;

    let rows = level.sectors.iter().map(|s| {
        let [top, bottom, left, right] = s.blockbox;
        let (x, y) = s.soundorg;
        [
            s.floorheight,
            s.ceilingheight,
            s.floorpic.into(),
            s.ceilingpic.into(),
            s.lightlevel.into(),
            s.special.into(),
            s.tag.into(),
            s.lines.len() as i32,
            top,
            bottom,
            left,
            right,
            x,
            y,
        ]
        .map(i64::from)
    });
    array("sectors", level.sectors.len(), hash(rows))?;

    let rows = level.sides.iter().map(|s| {
        [
            s.textureoffset,
            s.rowoffset,
            s.toptexture.into(),
            s.bottomtexture.into(),
            s.midtexture.into(),
            s.sector as i32,
        ]
        .map(i64::from)
    });
    array("sides", level.sides.len(), hash(rows))?;

    let rows = level.lines.iter().map(|l| {
        let [top, bottom, left, right] = l.bbox;
        [
            l.v1 as i32,
            l.v2 as i32,
            l.dx,
            l.dy,
            l.flags.into(),
            l.special.into(),
            l.tag.into(),
            l.sidenum[0].into(),
            l.sidenum[1].into(),
            top,
            bottom,
            left,
            right,
            l.slopetype as i32,
            l.backsector.map_or(-1, |s| s as i32),
        ]
        .map(i64::from)
    });
    array("lines", level.lines.len(), hash(rows))?;

    let rows = level.segs.iter().map(|s| {
        [
            s.v1 as i64,
            s.v2 as i64,
            s.offset.into(),
            s.angle.into(),
            s.sidedef as i64,
            s.linedef as i64,
        ]
    });
    array("segs", level.segs.len(), hash(rows))?;

    let rows = level
        .subsectors
        .iter()
        .map(|s| [s.sector as i64, s.numlines.into(), s.firstline.into()]);
    array("subsectors", level.subsectors.len(), hash(rows))?;

    let rows = level.nodes.iter().map(|n| {
        let [a, b] = n.bbox;
        [
            n.x,
            n.y,
            n.dx,
            n.dy,
            a[0],
            a[1],
            a[2],
            a[3],
            b[0],
            b[1],
            b[2],
            b[3],
            n.children[0].into(),
            n.children[1].into(),
        ]
        .map(i64::from)
    });
    array("nodes", level.nodes.len(), hash(rows))?;

    let blocks = level.blockmap.offsets();
    let rows = blocks.iter().map(|&b| [i64::from(b)]);
    array("blockmap", blocks.len(), hash(rows))?;

    let rows = game.thinkers.mobjs().map(|m| {
        [
            m.kind as i64,
            m.x.into(),
            m.y.into(),
            m.z.into(),
            m.angle.into(),
            m.flags.into(),
            m.health.into(),
            m.state.into(),
            m.tics.into(),
        ]
    });
    let (count, prndindex) = (game.thinkers.mobjs().count(), game.random.prndindex());
    writeln!(out, "things {count} {prndindex} {:016x}", hash(rows))
}

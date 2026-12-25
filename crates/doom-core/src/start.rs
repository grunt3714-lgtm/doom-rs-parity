//! How a game starts from the command line of the original (the end of
//! `D_DoomMain`, `m_argv.c`).

use crate::{
    game::{Game, GameMode},
    stop::Stop,
};

/// The arguments that are ported. Any other stops the run.
const KNOWN: [&str; 6] = ["-skill", "-episode", "-warp", "-nomonsters", "-fast", "-respawn"];

/// `myargv`, without the name of the program.
struct Args<'a>(&'a [String]);

impl<'a> Args<'a> {
    /// `M_CheckParmWithArgs`: the words from the first `name` on that has at
    /// least `count` words after it. What they are does not matter.
    fn find(&self, name: &str, count: usize) -> Option<&'a [String]> {
        let candidates = self.0.len().saturating_sub(count);
        let at = self.0[..candidates].iter().position(|a| a.eq_ignore_ascii_case(name))?;
        Some(&self.0[at..])
    }
}

/// `word[0] - zero`: only the first character counts.
fn digit(word: &str, zero: u8) -> i32 {
    i32::from(word.bytes().next().unwrap_or(0) as i8) - i32::from(zero)
}

/// `atoi`: the number at the start of the word, or 0.
fn atoi(word: &str) -> i32 {
    let digits = word.strip_prefix(['+', '-']).unwrap_or(word);
    let end = digits.bytes().take_while(u8::is_ascii_digit).count();
    let number = digits[..end].parse().unwrap_or(0);
    if word.starts_with('-') { -number } else { number }
}

impl Game {
    /// Starts the level that the arguments ask for.
    pub(crate) fn start(&mut self, args: &[String]) -> Result<(), Stop> {
        let is_known = |a: &str| KNOWN.iter().any(|k| k.eq_ignore_ascii_case(a));
        if let Some(arg) = args.iter().find(|a| a.starts_with('-') && !is_known(a)) {
            return Stop::unported(&format!("the argument {arg}"));
        }
        let args = Args(args);
        self.nomonsters = args.find("-nomonsters", 0).is_some();
        self.respawn = args.find("-respawn", 0).is_some();
        self.fast = args.find("-fast", 0).is_some();

        let skill = args.find("-skill", 1);
        let episode = args.find("-episode", 1);
        let warp = args.find("-warp", 1);
        if skill.or(episode).or(warp).is_none() {
            return Stop::unported("the title");
        }
        let skill = skill.map_or(2, |a| digit(&a[1], b'1'));
        let mut episode = episode.map_or(1, |a| digit(&a[1], b'0'));
        let mut map = 1;
        if let Some(warp) = warp {
            if self.mode == GameMode::Commercial {
                map = atoi(&warp[1]);
            } else {
                episode = digit(&warp[1], b'0');
                map = warp.get(2).map_or(1, |word| digit(word, b'0'));
            }
        }
        self.init_new(skill, episode, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::{room, PLAYER};

    fn words(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn arguments_choose_the_level() {
        let start = |line: &str| {
            let mut g = room(0, &[PLAYER]);
            g.start(&words(line)).map(|()| (g.skill, g.episode, g.map, g.nomonsters))
        };
        assert_eq!(start("-skill 4 -nomonsters -WARP 1 1"), Ok((3, 1, 1, true)));
        // The shareware data has one episode, and levels start at 1.
        assert_eq!(start("-warp 3"), Ok((2, 1, 1, false)));
        assert_eq!(start("-warp 1 -skill 0"), Ok((-1, 1, 1, false)));
        assert_eq!(start("-episode 1"), Ok((2, 1, 1, false)));
        // There is no such level here.
        assert!(matches!(start("-warp 1 2"), Err(Stop::Fatal(_))));
        for line in ["", "-skill", "-nomonsters", "-turbo -warp 1"] {
            assert!(matches!(start(line), Err(Stop::Unported(_))), "{line}");
        }
    }

    #[test]
    fn numbers_end_where_the_digits_end() {
        assert_eq!(["12", "7x", "-3", "+5", "x"].map(atoi), [12, 7, -3, 5, 0]);
    }
}

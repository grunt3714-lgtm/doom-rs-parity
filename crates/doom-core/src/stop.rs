//! Why the game cannot go on.

/// What ends a game from the inside. The functions that run a tic return it as
/// their error, so `?` stops at the same point as the original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    /// `I_Quit`: the game left by itself.
    Quit,
    /// `I_Error`: the original's fatal errors.
    Fatal(String),
    /// The game reached something that is not ported yet, named here. This is
    /// no result at all, so nothing may be compared with the original.
    Unported(String),
}

impl From<String> for Stop {
    fn from(message: String) -> Stop {
        Stop::Fatal(message)
    }
}

impl Stop {
    pub(crate) fn unported<T>(what: &str) -> Result<T, Stop> {
        Err(Stop::Unported(what.into()))
    }
}

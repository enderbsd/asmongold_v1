//! Which game this is: its manifest's version, and the build stamped into the binary, where one is.

#[derive(bevy::prelude::Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version {
    /// The game's `Cargo.toml` version.
    pub number: &'static str,
    /// The commit built; none in an unstamped build, which every build is until stamping is wired up.
    pub build: Option<&'static str>,
}

impl Version {
    /// The build, or that there is none.
    #[must_use]
    pub fn build(&self) -> &'static str {
        self.build.unwrap_or("unstamped")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} · {}", self.number, self.build())
    }
}

//! CLI verbosity level, derived from -q/--quiet and -v flags.
//!
//! Mirrors the Portage convention:
//!   `-q` / `--quiet`  → suppress non-essential output; only errors shown
//!   (default)         → errors, warnings, and info messages
//!   `-v` / `--verbose` → everything (debug and trace)
//!
//! When no explicit flag is given, `EMERGE_DEFAULT_OPTS` is inspected first so
//! that a user who has `--quiet` or `--verbose` in their make.conf gets the
//! same behaviour here by default.

/// CLI verbosity level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Verbosity {
    /// Suppress all non-essential output; only errors are shown.
    Quiet,
    /// Standard output (default): errors, warnings, and informational messages.
    #[default]
    Normal,
    /// Verbose output: all log events including debug and trace.
    Verbose,
}

impl Verbosity {
    /// Derive verbosity from explicit flags.
    ///
    /// If no explicit flags are given, falls back to parsing
    /// `emerge_default_opts` (the value of `EMERGE_DEFAULT_OPTS` from
    /// make.conf / portageq).
    pub fn from_flags(quiet: bool, verbose_count: u8, emerge_default_opts: &str) -> Self {
        if quiet {
            return Verbosity::Quiet;
        }
        if verbose_count > 0 {
            return Verbosity::Verbose;
        }
        Self::from_emerge_default_opts(emerge_default_opts)
    }

    /// Quick pre-parse of raw argv to detect verbosity before clap runs.
    ///
    /// Used in `main` to set `RUST_LOG` before the tracing subscriber is
    /// initialised (clap full-parse happens after tracing).
    pub fn early_detect() -> Self {
        for arg in std::env::args().skip(1) {
            match arg.as_str() {
                "-q" | "--quiet" => return Verbosity::Quiet,
                "-v" | "--verbose" => return Verbosity::Verbose,
                // clustered flags like -vv / -vvv
                s if s.starts_with('-')
                    && !s.starts_with("--")
                    && !s[1..].is_empty()
                    && s[1..].chars().all(|c| c == 'v') =>
                {
                    return Verbosity::Verbose;
                }
                _ => {}
            }
        }
        Verbosity::Normal
    }

    /// Parse verbosity from the `EMERGE_DEFAULT_OPTS` value.
    fn from_emerge_default_opts(opts: &str) -> Self {
        for token in opts.split_whitespace() {
            match token {
                "--quiet" | "-q" => return Verbosity::Quiet,
                "--verbose" | "-v" => return Verbosity::Verbose,
                // Clustered short flags: -vv, -vvv, -qq, -vq, -qv, etc.
                t if t.starts_with('-')
                    && t.len() > 1
                    && t[1..].chars().all(|c| c == 'v' || c == 'q') =>
                {
                    // Any 'q' in the cluster short-circuits to Quiet,
                    // regardless of whether 'v' chars are also present.
                    if t[1..].contains('q') {
                        return Verbosity::Quiet;
                    }
                    // All chars are 'v'.
                    return Verbosity::Verbose;
                }
                _ => {}
            }
        }
        Verbosity::Normal
    }

    /// The `RUST_LOG` level string to set when `RUST_LOG` is not already in
    /// the environment.
    ///
    /// - `Quiet`   → only errors surface.
    /// - `Normal`  → errors, warnings, and info (operator-relevant messages).
    /// - `Verbose` → all events including debug and trace.
    pub fn rust_log_level(self) -> &'static str {
        match self {
            Verbosity::Quiet => "error",
            Verbosity::Normal => "info",
            Verbosity::Verbose => "trace",
        }
    }

    /// The emerge flag to inject into `emerge_args` before submitting a
    /// workorder, if any.
    pub fn emerge_flag(self) -> Option<&'static str> {
        match self {
            Verbosity::Quiet => Some("--quiet"),
            Verbosity::Normal => None,
            Verbosity::Verbose => Some("--verbose"),
        }
    }

    /// Whether this is the `Verbose` level (log_level=trace; all events shown).
    pub fn is_verbose(self) -> bool {
        self >= Verbosity::Verbose
    }

    /// Whether this level suppresses non-essential messages.
    pub fn is_quiet(self) -> bool {
        self == Verbosity::Quiet
    }
}

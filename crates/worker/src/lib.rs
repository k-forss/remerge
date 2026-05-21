pub mod builder;
pub mod crossdev;
pub mod parity;
pub mod portage_setup;

/// Returns `true` if any of the supplied emerge args request verbose output.
///
/// Recognises `--verbose` and any short-flag cluster that contains the
/// character `v` (e.g. `-v`, `-vv`, `-vvv`, `-av`, `-pv`).  This mirrors
/// how Portage itself handles combined short options: Portage's
/// `insert_optional_args` pre-processing splits `-av` into `-a -v` before
/// feeding the args to argparse, so every character in a cluster counts
/// independently.
///
/// **Quiet-overrides-verbose**: if `--quiet` or a short-flag cluster
/// containing `q` is also present, this function returns `false` regardless
/// of any `v` flags.  This follows Portage's precedence — Portage stores
/// `--quiet` and `--verbose` as independent boolean flags and checks quiet
/// first in all output-level decisions; the only way to force verbose output
/// when quiet is active is to explicitly remove `--quiet` from the options
/// map (see `depgraph._show_circular_deps`).
pub fn emerge_args_verbose(emerge_args: &[String]) -> bool {
    // Quiet takes precedence — check it first (portage precedence).
    let has_quiet = emerge_args.iter().any(|a| {
        a == "--quiet" || (a.starts_with('-') && !a.starts_with("--") && a[1..].contains('q'))
    });
    if has_quiet {
        return false;
    }
    emerge_args.iter().any(|a| {
        a == "--verbose" || (a.starts_with('-') && !a.starts_with("--") && a[1..].contains('v'))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbose_flag_exact() {
        assert!(emerge_args_verbose(&["--verbose".to_string()]));
        assert!(emerge_args_verbose(&["-v".to_string()]));
    }

    #[test]
    fn verbose_flag_clusters() {
        // Portage expands -av to -a -v; any cluster char counts.
        assert!(emerge_args_verbose(&["-av".to_string()]));
        assert!(emerge_args_verbose(&["-pv".to_string()]));
        assert!(emerge_args_verbose(&["-vv".to_string()]));
        assert!(emerge_args_verbose(&["-avk".to_string()]));
    }

    #[test]
    fn verbose_false_when_absent() {
        assert!(!emerge_args_verbose(&[]));
        assert!(!emerge_args_verbose(&[
            "-a".to_string(),
            "@world".to_string()
        ]));
        assert!(!emerge_args_verbose(&["--ask".to_string()]));
    }

    #[test]
    fn quiet_overrides_verbose_portage_precedence() {
        // -q alone → not verbose
        assert!(!emerge_args_verbose(&["-q".to_string()]));
        assert!(!emerge_args_verbose(&["--quiet".to_string()]));
        // -q wins even when -v is also present (portage precedence)
        assert!(!emerge_args_verbose(&["-q".to_string(), "-v".to_string()]));
        assert!(!emerge_args_verbose(&[
            "--quiet".to_string(),
            "--verbose".to_string()
        ]));
        // Cluster containing both q and v — quiet wins
        assert!(!emerge_args_verbose(&["-qv".to_string()]));
        assert!(!emerge_args_verbose(&["-av".to_string(), "-q".to_string()]));
    }
}

pub mod builder;
pub mod crossdev;
pub mod parity;
pub mod portage_setup;

/// Returns `true` if any of the supplied emerge args request verbose output.
///
/// Recognises `--verbose`, `-v`, and clustered short flags like `-vv` / `-vvv`.
/// Use this instead of inline detection so verbosity logic stays consistent
/// across worker code paths.
pub fn emerge_args_verbose(emerge_args: &[String]) -> bool {
    emerge_args.iter().any(|a| {
        matches!(a.as_str(), "--verbose" | "-v")
            || (a.starts_with('-')
                && !a.starts_with("--")
                && !a[1..].is_empty()
                && a[1..].chars().all(|c| c == 'v'))
    })
}

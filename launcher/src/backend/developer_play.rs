//! Account and unsigned-developer policy for CLI Play.
use super::*;

/// [`client`], playing as `who` for this launch only (`play --account`).
pub fn client_as(tag: &str, who: Option<&str>) -> Result<Command, String> {
    Ok(client_as_with_recheck(tag, who)?.0)
}

/// [`client_as`] with the account to recheck once the game runs (its kept ownership answer
/// started it, [`account::GameSession::recheck`]): the caller runs it only after the command
/// spawned, so a start that never happens asks nothing. Prints a renewed sign-in that wasn't kept,
/// also when the game can't start.
pub fn client_as_with_recheck(
    tag: &str,
    who: Option<&str>,
) -> Result<(Command, Option<String>), String> {
    let client = client_leaving_unsaved(tag, who);
    if let Some(e) = account::take_unsaved() {
        eprintln!("{e}");
    }
    client
}

/// [`client_as_with_recheck`] for a caller that says [`account::take_unsaved`] itself.
pub fn client_leaving_unsaved(
    tag: &str,
    who: Option<&str>,
) -> Result<(Command, Option<String>), String> {
    if let Some(error) = game_architecture_launch_error(tag) {
        return Err(error);
    }
    let sign_in_step = PlayStepTimer::start("reading the sign-in");
    let session = if crate::developer_offline::enabled(tag) && who.is_none() {
        match crate::developer_offline::require_capability(tag) {
            Ok(()) => {
                sign_in_step.done_with("offline");
                None
            }
            Err(e) => {
                sign_in_step.failed(PlayStepFailure::Unavailable);
                return Err(e);
            }
        }
    } else {
        match who {
            None => {
                sign_in_step.done();
                Some(account::session_for_game(&game_home()))
            }
            Some(who) => {
                // An account that isn't signed in is the only `--account` refusal left: anything
                // the services can't answer plays offline instead.
                match account::session_for_game_as(&game_home(), who) {
                    Ok(session) => {
                        sign_in_step.done();
                        Some(session)
                    }
                    Err(e) => {
                        sign_in_step.failed(PlayStepFailure::Account);
                        return Err(format!("{e} {}", crate::i18n::tr(SIGN_IN_HINT)));
                    }
                }
            }
        }
    };
    let prepared_step = PlayStepTimer::start("checking prepared files");
    if let Err(e) = need_prepared(tag) {
        prepared_step.failed(PlayStepFailure::Unavailable);
        account::discard_unread_sessions();
        return Err(e);
    }
    prepared_step.done();
    let assets_step = PlayStepTimer::start("checking the game's assets");
    complete_assets(tag);
    assets_step.done();
    let index_step = PlayStepTimer::start("syncing the registry index");
    crate::browser::horizon::before_play(&game_home());
    index_step.done();
    let mut cmd = client_command(tag);
    let mut recheck = None;
    if let Some(session) = session {
        recheck = session.recheck;
        // Without a session the game plays under the name Settings says (or its own).
        if session.file.is_none() {
            set_local_name(&mut cmd, &Settings::load());
        }
        if let Some(file) = session.file {
            cmd.arg("--session-file").arg(file);
        }
        cmd.envs(session.env);
        if let Some(e) = session.offline {
            eprintln!("Playing offline: {e}");
        }
    } else {
        crate::developer_offline::mark(&mut cmd);
        eprintln!("{}", crate::i18n::tr(crate::developer_offline::NOTICE));
    }
    append_game_args(&mut cmd);
    Ok((cmd, recheck))
}

/// The name to play under when no account's session goes with the game: the player's own
/// (`Settings::player_name`), or the game's own kept name when that is empty. The game reads it
/// as `HORIZON_PLAYER_NAME` and keeps the offline UUID of whatever name it plays under.
pub fn set_local_name(cmd: &mut Command, settings: &Settings) {
    if let Some(name) = settings.player_name.as_deref() {
        if !name.is_empty() {
            cmd.env("HORIZON_PLAYER_NAME", name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_local_name_goes_to_the_game_only_when_configured() {
        let named = |settings: &Settings| {
            let mut cmd = Command::new("game");
            set_local_name(&mut cmd, settings);
            cmd.get_envs()
                .find(|(key, _)| *key == "HORIZON_PLAYER_NAME")
                .and_then(|(_, value)| value.map(|v| v.to_string_lossy().into_owned()))
        };
        let with = |name: Option<&str>| Settings {
            player_name: name.map(str::to_owned),
            ..Settings::default()
        };
        assert_eq!(named(&with(Some("Notch"))).as_deref(), Some("Notch"));
        // Nothing configured, or configured empty: the game keeps its own kept name.
        assert_eq!(named(&with(None)), None);
        assert_eq!(named(&with(Some(""))), None);
    }
}

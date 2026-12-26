//! Applying account or unsigned-developer sessions to GUI Play, on the start's thread: what the
//! window knew when Play was pressed ([`Plan`]) and the accounts' answer make the game's
//! command, and the window hears back once, when the game can start.
use super::*;
use horizon_launcher::backend::PlayFound;

/// What Play takes from the window when it is pressed.
pub(crate) struct Plan {
    pub(crate) tag: String,
    pub(crate) instance_id: Option<String>,
    /// A pack's Play button plays that pack; Play plays the selected instance.
    pub(crate) pack: Option<std::path::PathBuf>,
    pub(crate) joining: Option<String>,
    pub(crate) quick_play: Option<(&'static str, String)>,
}

/// What turns the game's command into the instance's, on the start's thread.
pub(crate) type Profile = Box<dyn FnOnce(&mut std::process::Command) -> Result<(), String> + Send>;

/// The game's command past the gate, before the instance's profile is applied to it.
pub(crate) struct Ready {
    pub(crate) cmd: std::process::Command,
    pub(crate) launch: horizon_launcher::launch::Launch,
    pub(crate) profile: Profile,
    pub(crate) run: Option<String>,
}

/// The game's command for `plan` with the accounts' `session`: `None` is the unsigned
/// developer's launch, `Some` is a normal start — online with a session file when an account's
/// sign-in provides one, offline under the game's own (or Settings' Player) name when none
/// does. An error is what the window says instead of starting.
pub(crate) fn command(
    plan: Plan,
    session: Option<account::GameSession>,
    found: &mut PlayFound,
) -> Result<Ready, String> {
    let Plan {
        tag,
        instance_id,
        pack,
        joining,
        quick_play,
    } = plan;
    let mut cmd = backend::client_command(&tag);
    match session {
        Some(account::GameSession {
            file,
            offline,
            env,
            recheck,
        }) => {
            found.owner = Some(file.is_some() || recheck.is_some());
            found.recheck = recheck;
            // Without a session the game plays under the name Settings says (or its own).
            if file.is_none() {
                backend::set_local_name(&mut cmd, &backend::Settings::load());
            }
            if let Some(file) = file {
                cmd.arg("--session-file").arg(file);
            }
            cmd.envs(env);
            // Still play, offline, and say why.
            found.notice = offline.map(|e| format!("Playing offline: {e}"));
        }
        None => {
            horizon_launcher::developer_offline::require_capability(&tag)?;
            horizon_launcher::developer_offline::mark(&mut cmd);
            found.notice = Some(tr(horizon_launcher::developer_offline::NOTICE).into());
        }
    }
    let instance = match (&pack, instance_id.as_deref()) {
        (Some(work), _) => instances::pack_for_launch(work),
        (None, Some(id)) => instances::for_launch_id(id),
        (None, None) => {
            Err(tr("This instance no longer exists. Choose another instance to play.").into())
        }
    }
    .and_then(|instance| {
        if instance.resolve_version(None)? != tag {
            return Err(tr("The instance's version changed. Press Play again.").into());
        }
        Ok(instance)
    });
    let instance = match instance {
        Ok(instance) => instance,
        Err(e) => {
            account::discard_unread_sessions();
            return Err(e);
        }
    };
    let run = Some(instance.id.clone());
    // What follows the profile's own arguments, in the same order: the player's extra
    // arguments come last, to add to the launcher's or override them.
    let mut after = std::process::Command::new("");
    if let Some(code) = joining {
        if let Err(e) = backend::join_friend(&mut after, &code) {
            found.notice = Some(e);
        }
    }
    if let Some((flag, value)) = quick_play {
        after.arg(flag).arg(value);
    }
    backend::append_game_args(&mut after);
    let after: Vec<_> = after.get_args().map(ToOwned::to_owned).collect();
    // Last, around every argument: the instance's pre-launch command, wrapper and variables.
    found.vars = instance.vars(cmd.get_program());
    let vars = found.vars.clone();
    let launch = instance.launch.clone();
    // A pack's carried mods are read whole for its profile.
    let profile = move |cmd: &mut std::process::Command| {
        instances::apply(cmd, &instance)?;
        cmd.args(after);
        cmd.envs(vars.iter().map(|(k, v)| (k, v)));
        Ok(())
    };
    Ok(Ready {
        cmd,
        launch,
        profile: Box::new(profile),
        run,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An account-less start is not a refusal: with no session the game still gets its command
    /// (under the game's own name), and only the instance's own question can fail it.
    #[test]
    fn an_accountless_session_still_makes_a_command() {
        let mut found = PlayFound::default();
        let plan = Plan {
            tag: "nightly-2026-11-19".into(),
            instance_id: None,
            pack: None,
            joining: None,
            quick_play: None,
        };
        let ready = command(plan, Some(account::GameSession::default()), &mut found);
        let Err(e) = ready else {
            panic!("without an instance the start fails, but never for want of an account");
        };
        assert!(
            e.contains("instance"),
            "the failure is the missing instance, not a sign-in refusal: {e}"
        );
        assert_eq!(found.owner, Some(false), "no account session, no owner");
    }
}

//! Whether a producer's timber policy declares a channel, asked where
//! timber's answer has no place for one: timber leaves out a channel that
//! nothing has moved, declared or not, so the policy alone tells one that
//! waits for its first version from a misspelt name. It is read from the
//! producer's default branch on GitHub, through `gh api` signed in as the
//! asker, which is sent the repository and the file's path alone.
//!
//! Of the policy, only what makes a channel is read: each component has
//! `beta` and `stable`, which timber gives; a `[channels]` table makes one,
//! or by a name with one `*` each that the pattern covers; and so does an
//! installation that is manual or comes after another, by its own name.

use std::path::Path;

use headwater_core::Identity;
use toml::{Table, Value};

use crate::seams::{Ran, Run};

/// Where a producer's policy stands in its tree.
const PATH: &str = ".config/timber.toml";

/// The channels that timber gives each component, whatever its policy says.
const GIVEN: [&str; 2] = ["beta", "stable"];

/// Whether the policy of the repository that `identity` names declares
/// `channel` for `component`, or for the repository's own where it is none:
/// or why it does not, or why it could not be read.
pub fn declares<R: Run>(
    run: &R,
    dir: &Path,
    identity: &Identity,
    component: Option<&str>,
    channel: &str,
) -> Result<(), String> {
    let Some((owner, name)) = identity.github_repository() else {
        return Err(format!("{identity} names no repository on GitHub"));
    };
    let whose = format!("{owner}/{name}'s {PATH}");
    let unread = |why: String| format!("{whose} could not be read: {why}");
    let text = file(run, dir, owner, name).map_err(unread)?;
    let policy: Table = text
        .parse()
        .map_err(|error: toml::de::Error| unread(error.message().to_string()))?;
    declared(&policy, name, component, channel).map_err(|why| format!("{whose} declares {why}"))
}

/// The policy's text on the default branch of `owner`/`name`.
fn file<R: Run>(run: &R, dir: &Path, owner: &str, name: &str) -> Result<String, String> {
    let path = format!("repos/{owner}/{name}/contents/{PATH}");
    let raw = "Accept: application/vnd.github.raw+json";
    match run.run("gh", &["api", "-H", raw, &path], dir, &[]) {
        Ran::NotFound => Err("gh cannot be started: it is not on the asker's path".into()),
        Ran::Stopped(words) => Err(words),
        Ran::Ended {
            success: true,
            stdout,
            ..
        } => String::from_utf8(stdout).map_err(|error| error.to_string()),
        Ran::Ended { stderr, .. } => {
            let words = String::from_utf8_lossy(&stderr).trim().to_string();
            Err(if words.is_empty() {
                "gh failed and said nothing".to_string()
            } else {
                words
            })
        }
    }
}

/// Whether `policy`, of the repository called `repository`, declares
/// `channel` for `component`, or what it declares none of.
fn declared(
    policy: &Table,
    repository: &str,
    component: Option<&str>,
    channel: &str,
) -> Result<(), String> {
    let components: Vec<&str> = policy
        .get("component")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|one| one.get("name")?.as_str())
        .collect();
    // A policy that names components names each of its tables' too.
    let of = match (component, components.is_empty()) {
        (None, true) => None,
        (Some(component), true) => return Err(format!("no component {component}")),
        (component, false) => {
            let wanted = component.unwrap_or(repository);
            if !components.contains(&wanted) {
                return Err(format!(
                    "no component {wanted}: its components are {}",
                    components.join(", ")
                ));
            }
            Some(wanted)
        }
    };
    let tables = |kind: &str| {
        let all = policy.get(kind)?;
        of.map_or(Some(all), |of| all.get(of))?.as_table()
    };
    let named = tables("channels").is_some_and(|channels| {
        channels
            .keys()
            .any(|name| name == channel || covers(name, channel))
    });
    let made = tables("installations")
        .and_then(|installations| installations.get(channel))
        .is_some_and(|installation| {
            installation.get("policy").and_then(Value::as_str) == Some("manual")
                || installation.get("after").is_some()
        });
    if GIVEN.contains(&channel) || named || made {
        Ok(())
    } else {
        let of = of.map_or_else(String::new, |of| format!(" of {of}"));
        Err(format!("no channel {channel}{of}"))
    }
}

/// Whether `pattern`, a name with a `*`, covers `channel`, with one
/// character or more in the star's place.
fn covers(pattern: &str, channel: &str) -> bool {
    pattern.split_once('*').is_some_and(|(before, after)| {
        channel.len() > before.len() + after.len()
            && channel.starts_with(before)
            && channel.ends_with(after)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(policy: &str, component: Option<&str>, channel: &str) -> Result<(), String> {
        declared(&policy.parse().unwrap(), "flume", component, channel)
    }

    #[test]
    fn not_yet_policy_of_a_repository_with_no_component() {
        let policy = "[channels.\"alpha/*\"]\nbranches = \"bolt/*\"\n\n\
                      [installations.prod]\nchannel = \"stable\"\npolicy = \"manual\"\n\n\
                      [installations.eu]\nafter = [\"prod\"]\n\n\
                      [installations.site]\nchannel = \"beta\"\n";
        for channel in ["beta", "stable", "alpha/x", "prod", "eu"] {
            assert_eq!(asked(policy, None, channel), Ok(()), "{channel}");
        }
        for channel in ["stabel", "alpha/", "site"] {
            let why = asked(policy, None, channel).unwrap_err();
            assert_eq!(why, format!("no channel {channel}"));
        }
        let why = asked(policy, Some("cli"), "stable").unwrap_err();
        assert_eq!(why, "no component cli");
    }

    #[test]
    fn not_yet_policy_of_components() {
        let policy = "[[component]]\nname = \"flume\"\n\n[[component]]\nname = \"site\"\n\n\
                      [channels.site.edge]\n";
        assert_eq!(asked(policy, None, "stable"), Ok(()));
        assert_eq!(asked(policy, Some("site"), "edge"), Ok(()));
        let why = asked(policy, None, "edge").unwrap_err();
        assert_eq!(why, "no channel edge of flume");
        let why = asked(policy, Some("stie"), "stable").unwrap_err();
        assert_eq!(why, "no component stie: its components are flume, site");
    }
}

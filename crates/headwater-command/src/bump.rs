//! The plan of `headwater bump`: what the plugin's bump asks, asked. The
//! dependency channel of each dependency that the parameters name is asked
//! first, once, then each file that a move would name, in the first hour
//! after the channel moved to the version, all before any move runs.

use std::path::Path;

use headwater_boomdrive::bump::{self, Params, Plan};
use headwater_core::Reading;
use headwater_lookups::release_files;
use headwater_lookups::seams::{Http, Run};
use headwater_lookups::timber::VersionsSource;

use crate::check;

/// The plan at `now`, in RFC 3339, of the bump that `params` ask of the
/// checkout at `repo`, read as `reading`: each dependency's move spelled to
/// where its channel and its files let it go, by what `lookups` and `http`
/// answer. Nothing is asked where no dependency named has a channel.
pub fn planned<S: VersionsSource, R: Run>(
    params: &Params,
    reading: &Reading,
    repo: &Path,
    lookups: check::Lookups<S, R>,
    http: &impl Http,
    now: &str,
) -> Plan {
    let asked = bump::asks(params, reading);
    if asked.is_empty() {
        return bump::plan(params, reading, &[], now);
    }
    let answers = check::ask(repo, lookups, &asked);
    let heads: Vec<bump::Head> = asked
        .into_iter()
        .map(|asked| bump::Head {
            head: answers.head(&asked.identity, &asked.channel),
            moves: answers.moves(&asked.identity, &asked.channel),
            moved_at: answers.moved_at(&asked.identity, &asked.channel),
            notes: answers.notes(&asked.identity, &asked.channel),
            identity: asked.identity,
            channel: asked.channel,
        })
        .collect();
    let plan = bump::plan(params, reading, &heads, now);
    let files = release_files::ask(http, &plan.files());
    plan.with_files(&files)
}

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
#[allow(dead_code, reason = "these tests start no program and no process")]
mod support;

#[cfg(test)]
mod tests {
    use headwater_boomdrive::bump::Verdict;
    use headwater_core::flake::FLAKE;
    use headwater_core::{Config, Files, RepositoryState};
    use headwater_lookups::seams::{key, Ran, Recorded};
    use serde_json::{json, Value};

    use super::*;

    /// timber's `stable` of cli, moved to 1.2.3 and then, at 11:06:41, to
    /// 1.3.0.
    struct Stable;

    impl VersionsSource for Stable {
        fn versions(&self, _: &str, owner: &str, name: &str) -> Result<Value, String> {
            assert_eq!((owner, name), ("acme", "cli"));
            let versions = [("1.2.3", ""), ("1.3.0", "")];
            let mut answer = support::stable_of("cli", &["1.2.3", "1.3.0"], &versions);
            answer["value"]["repositories"][0]["repository"]["owner"] = json!(owner);
            Ok(answer)
        }
    }

    struct NoRun;

    impl Run for NoRun {
        fn run(&self, program: &str, _: &[&str], _: &Path, _: &[(&str, &str)]) -> Ran {
            panic!("{program} was started")
        }
    }

    const SYSTEMS: [&str; 2] = ["aarch64-darwin", "x86_64-linux"];

    fn file(version: &str, system: &str) -> String {
        format!("https://github.com/acme/cli/releases/download/v{version}/cli-{system}.tar.gz")
    }

    /// The plan, two minutes after `stable` moved to 1.3.0, of a flake that
    /// takes cli's files for two systems at `v1.2.3` under `binding`, where
    /// the servers answer the files of 1.3.0 with `statuses`; and the
    /// addresses asked.
    fn plan_of(binding: &str, statuses: [u16; 2]) -> (Plan, Vec<String>) {
        let mut nodes = json!({"root": {"inputs": {}}});
        let mut nix = String::new();
        for system in SYSTEMS {
            let (name, url) = (format!("cli-{system}"), file("1.2.3", system));
            nodes["root"]["inputs"][&name] = json!(name);
            nodes[&name] = json!({"flake": false, "original": {"type": "tarball", "url": url}});
            nix.push_str(&format!("{name}.url = \"{url}\";\n"));
        }
        let lock = json!({"nodes": nodes, "root": "root", "version": 7}).to_string();
        let files = Files::inline([("flake.lock", lock.as_str()), ("flake.nix", &nix)]);
        let config = Config::parse(binding).unwrap();
        let reading = Reading {
            state: RepositoryState {
                path: "/work/web-app".into(),
                commit: None,
                changes: false,
            },
            deps: FLAKE.read(&files, &config).unwrap(),
            config,
            descriptions: vec!["nix-flake".into()],
        };
        let params = Params::read(
            r#"[{"identity": "pkg:github/acme/cli", "version": "1.3.0", "host-steps": "none"}]"#,
        )
        .unwrap();
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("files")).unwrap();
        for (system, status) in SYSTEMS.into_iter().zip(statuses) {
            let answer = format!("files/{}.json", key(&file("1.3.0", system)));
            std::fs::write(
                root.path().join(answer),
                json!({"status": status}).to_string(),
            )
            .unwrap();
        }
        let http = Recorded::new(root.path());
        let lookups = check::Lookups {
            timber: Stable,
            drive: Box::new(|_| Ok("d1".to_string())),
            run: NoRun,
        };
        let now = "2026-11-18T11:08:41Z";
        let plan = planned(&params, &reading, root.path(), lookups, &http, now);
        let mut asked = http.asked();
        asked.sort();
        (plan, asked)
    }

    const ON_STABLE: &str =
        "[[timber]]\nidentities = [\"pkg:github/acme/cli\"]\nchannel = \"stable\"\n";

    #[test]
    fn bump_asks_for_each_file_of_the_version() {
        let (plan, asked) = plan_of(ON_STABLE, [200, 200]);
        assert_eq!(asked, SYSTEMS.map(|system| file("1.3.0", system)));
        assert!(matches!(plan.planned[0].verdict, Verdict::Move(_)));
    }

    #[test]
    fn bump_leaves_a_version_whose_file_is_not_there() {
        let (plan, _) = plan_of(ON_STABLE, [200, 404]);
        assert_eq!(
            plan.planned[0].verdict,
            Verdict::NotYet {
                files: vec![file("1.3.0", "x86_64-linux")]
            }
        );
    }

    /// timber's answer is not asked for either.
    #[test]
    fn bump_asks_for_no_file_of_a_tool_with_no_channel() {
        let (plan, asked) = plan_of("", [404, 404]);
        assert!(asked.is_empty());
        assert!(matches!(plan.planned[0].verdict, Verdict::Cannot(_)));
    }
}

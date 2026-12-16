//! The watch list dependency description: each `[[entry]]` of
//! `.config/headwater-watch.toml`, for the pins only an evaluation of the
//! repository gives. An entry names its dependency's Package URL outright,
//! its label, its pin and its claims, and where it states them, its
//! upstream repository on GitHub and its tag scheme.
//!
//! ```toml
//! [[entry]]
//! name = "mise"
//! purl = "pkg:github/jdx/mise"
//! pin = "2026.10.10"
//! claims = ["lib/release-sources.nix:42"]
//! calendar = true
//!
//! [[entry]]
//! name = "acme-cli"
//! purl = "pkg:npm/acme-cli"
//! pin = "1.2.0"
//! upstream = "acme/cli"
//! tag_prefix = "cli-v"
//! ```

use serde::Deserialize;

use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::Files;
use crate::identity::Identity;
use crate::reading::Types;
use crate::version::{Rules, TagScheme};

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "watch-list";

/// The Package URL types of the identities it can declare: every type,
/// since an entry names any Package URL outright.
pub const TYPES: Types = Types::Every;

/// Where the file stands in a repository state.
pub const PATH: &str = ".config/headwater-watch.toml";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    name: String,
    purl: String,
    pin: String,
    #[serde(default)]
    claims: Vec<String>,
    upstream: Option<String>,
    tag_prefix: Option<String>,
    #[serde(default)]
    calendar: bool,
}

/// What the profile reads of the tracked watch list; none where the
/// checkout tracks none, so that a repository that binds no description
/// binds this one only where it tracks a watch list.
pub fn read(files: &Files) -> Option<Deps> {
    let text = files.text(PATH)?;
    let mut deps = Deps::default();
    let value: toml::Table = match toml::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            deps.unread.push(unread(
                PATH,
                format!("{PATH} does not parse: {}", error.message()),
            ));
            return Some(deps);
        }
    };
    // Each key but an array of `[[entry]]` tables is one the file does not
    // define, and would leave its entries unread with nothing said.
    for (key, given) in &value {
        let reason = match (key.as_str(), given) {
            ("entry", toml::Value::Array(_)) => continue,
            ("entry", _) => format!(
                "{PATH} writes its entry as one table, [entry]; each entry is written [[entry]]"
            ),
            (other, _) => format!(
                "{PATH} holds {other}, a key the file does not define; each entry is written [[entry]]"
            ),
        };
        deps.unread.push(unread(PATH, reason));
    }
    for (n, given) in value
        .get("entry")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        let name = given
            .get("name")
            .and_then(toml::Value::as_str)
            .map_or_else(|| (n + 1).to_string(), str::to_string);
        let location = format!("{PATH}#/entry/{name}");
        match entry(given, &location) {
            Ok((identity, declaration)) => deps.dependencies.push(Dependency {
                identity,
                declarations: vec![declaration],
            }),
            Err(reason) => deps.unread.push(unread(&location, reason)),
        }
    }
    Some(Deps::merge([deps]))
}

fn unread(location: &str, reason: String) -> Unread {
    Unread {
        description: PROFILE.to_string(),
        location: location.to_string(),
        reason,
    }
}

/// Each key an entry defines, and what its value is.
const KEYS: [(&str, &str); 7] = [
    ("name", "text"),
    ("purl", "text"),
    ("pin", "text"),
    ("claims", "a list of text"),
    ("upstream", "text"),
    ("tag_prefix", "text"),
    ("calendar", "true or false"),
];

/// Whether `value` is what the entry's `key` holds.
fn of_its_type(key: &str, value: &toml::Value) -> bool {
    match key {
        "claims" => value
            .as_array()
            .is_some_and(|claims| claims.iter().all(toml::Value::is_str)),
        "calendar" => value.is_bool(),
        _ => value.is_str(),
    }
}

fn entry(given: &toml::Value, location: &str) -> Result<(Identity, Declaration), String> {
    // A key given a value not of its type is named, as serde's words for it
    // do not.
    if let Some(table) = given.as_table() {
        for (key, holds) in KEYS {
            if let Some(value) = table.get(key).filter(|v| !of_its_type(key, v)) {
                return Err(format!("its {key} is {value}, not {holds}"));
            }
        }
    }
    let entry = Entry::deserialize(given.clone()).map_err(|e| e.message().to_string())?;
    let identity = Identity::parse(&entry.purl).ok_or_else(|| {
        format!(
            "its purl {} is not a Package URL without a version",
            entry.purl
        )
    })?;
    let upstream = match &entry.upstream {
        None => None,
        Some(upstream) => {
            let (owner, repo) = upstream
                .split_once('/')
                .filter(|(o, r)| !o.is_empty() && !r.is_empty() && !r.contains('/'))
                .ok_or_else(|| format!("its upstream {upstream} is not <owner>/<repo>"))?;
            Some(Identity::github(owner, repo))
        }
    };
    let tag_scheme = TagScheme {
        prefix: entry.tag_prefix.clone().unwrap_or_else(|| "v".to_string()),
        calendar: entry.calendar,
    };
    let pin = Rules::of(&identity, &tag_scheme).normal(&entry.pin);
    Ok((
        identity,
        Declaration {
            description: PROFILE.to_string(),
            location: location.to_string(),
            says: entry.pin.clone(),
            pin: Pin::Known(pin),
            label: Some(entry.name),
            tag_scheme: Some(tag_scheme),
            range: None,
            claims: entry.claims,
            upstream,
            registry: None,
            tool: None,
            revision: None,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_text(text: &str) -> Deps {
        read(&Files::inline([(PATH, text)])).unwrap()
    }

    const TOOLS: [(&str, &str, &str); 14] = [
        ("mise", "pkg:github/jdx/mise", "2026.10.10"),
        ("sluice", "pkg:github/boomdrivedev/sluice", "0.97.2"),
        ("flume", "pkg:github/boomdrivedev/flume", "0.4.1"),
        ("timber", "pkg:github/boomdrivedev/timber", "0.22.0"),
        ("weir", "pkg:github/boomdrivedev/weir", "0.3.0"),
        ("millpond", "pkg:github/boomdrivedev/millpond", "0.2.0"),
        ("boom", "pkg:github/boomdrivedev/boom", "0.9.0"),
        ("worktrunk", "pkg:github/max-sixty/worktrunk", "0.80.0"),
        ("gh", "pkg:github/cli/cli", "2.62.0"),
        ("jq", "pkg:github/jqlang/jq", "1.7.1"),
        ("ripgrep", "pkg:github/burntsushi/ripgrep", "14.1.1"),
        ("moon", "pkg:github/moonrepo/moon", "1.30.0"),
        ("biome", "pkg:npm/%40biomejs/biome", "1.9.4"),
        ("ruff", "pkg:pypi/ruff", "0.6.9"),
    ];

    #[test]
    fn s11_fourteen_tools_keep_their_identities() {
        let text: String = TOOLS
            .iter()
            .map(|(name, purl, pin)| {
                let claims = if *name == "mise" {
                    "claims = [\"lib/release-sources.nix:42\"]\n"
                } else {
                    ""
                };
                format!(
                    "[[entry]]\nname = \"{name}\"\npurl = \"{purl}\"\npin = \"{pin}\"\n{claims}\n"
                )
            })
            .collect();
        let deps = read_text(&text);
        assert_eq!(deps.dependencies.len(), 14);
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        let mise = deps
            .dependencies
            .iter()
            .find(|d| d.identity.to_string() == "pkg:github/jdx/mise")
            .unwrap();
        let declaration = &mise.declarations[0];
        assert_eq!(declaration.label.as_deref(), Some("mise"));
        assert_eq!(declaration.pin, Pin::Known("2026.10.10".into()));
        assert_eq!(declaration.claims, vec!["lib/release-sources.nix:42"]);
        assert_eq!(
            declaration.location,
            ".config/headwater-watch.toml#/entry/mise"
        );
        let scheme = declaration.tag_scheme.as_ref().unwrap();
        assert_eq!((scheme.prefix.as_str(), scheme.calendar), ("v", false));
    }

    /// An entry without a `name` or a `pin` is unread with the reason, and
    /// a well-formed one beside it is read.
    #[test]
    fn one_an_entry_without_a_name_or_a_pin() {
        let deps = read_text(
            "[[entry]]\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\n\n[[entry]]\nname = \"jq\"\npurl = \"pkg:github/jqlang/jq\"\n\n[[entry]]\nname = \"gh\"\npurl = \"pkg:github/cli/cli\"\npin = \"2.62.0\"\n",
        );
        assert_eq!(deps.dependencies.len(), 1);
        assert_eq!(deps.unread.len(), 2, "{deps:?}");
        assert_eq!(deps.unread[0].location, format!("{PATH}#/entry/1"));
        assert!(deps.unread[0].reason.contains("name"), "{deps:?}");
        assert_eq!(deps.unread[1].location, format!("{PATH}#/entry/jq"));
        assert!(deps.unread[1].reason.contains("pin"), "{deps:?}");
    }

    /// A table the file does not define, `[entry]` or `[[entries]]`, is one
    /// unread declaration at its path naming it, beside every entry that is
    /// well formed.
    #[test]
    fn one_a_misnamed_table_is_unread() {
        let one = read_text(
            "[entry]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\n",
        );
        assert!(one.dependencies.is_empty());
        assert_eq!(one.unread.len(), 1, "{one:?}");
        assert_eq!(one.unread[0].location, PATH);
        assert!(one.unread[0].reason.contains("one table, [entry]"));

        let misspelt = read_text(
            "[[entries]]\nname = \"jq\"\npurl = \"pkg:github/jqlang/jq\"\npin = \"1.7.1\"\n\n[[entry]]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\n",
        );
        assert_eq!(misspelt.dependencies.len(), 1);
        assert_eq!(misspelt.unread.len(), 1, "{misspelt:?}");
        assert_eq!(misspelt.unread[0].location, PATH);
        assert!(misspelt.unread[0].reason.contains("holds entries"));
    }

    #[test]
    fn c1_a_prefixed_tag_scheme_and_an_upstream() {
        let deps = read_text(
            "[[entry]]\nname = \"acme-cli\"\npurl = \"pkg:npm/acme-cli\"\npin = \"1.2.0\"\nupstream = \"acme/tools\"\ntag_prefix = \"cli-v\"\n\n[[entry]]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\ncalendar = true\n",
        );
        let cli = &deps.dependencies[1].declarations[0];
        assert_eq!(
            cli.upstream.as_ref().map(ToString::to_string).as_deref(),
            Some("pkg:github/acme/tools")
        );
        let scheme = cli.tag_scheme.as_ref().unwrap();
        assert_eq!(
            scheme.version_of("cli-v1.2.3", Rules::Semver).as_deref(),
            Some("1.2.3")
        );
        let mise = &deps.dependencies[0];
        assert!(mise.tag_scheme().calendar);
        assert_eq!(mise.rules(), Rules::Calendar);
    }

    #[test]
    fn one_an_entry_that_misnames_is_unread() {
        let deps = read_text(
            "[[entry]]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise@2026.10.10\"\npin = \"2026.10.10\"\n\n[[entry]]\nname = \"sluice\"\npurl = \"pkg:github/boomdrivedev/sluice\"\npin = \"0.97.2\"\n\n[[entry]]\nname = \"odd\"\npurl = \"pkg:github/a/b\"\npin = \"1.0.0\"\nchannel = \"stable\"\n",
        );
        assert_eq!(deps.dependencies.len(), 1);
        assert_eq!(deps.unread.len(), 2);
        assert!(deps.unread[0]
            .reason
            .contains("not a Package URL without a version"));
        assert!(deps.unread[1].reason.contains("channel"));
        let broken = read_text("[[entry]\n");
        assert_eq!(broken.unread[0].location, PATH);
    }

    /// An upstream that is not `<owner>/<repo>`, and a key given a value
    /// not of its type, each leave their entry unread naming it, beside a
    /// well-formed entry.
    #[test]
    fn one_an_upstream_and_a_key_of_the_wrong_type() {
        let deps = read_text(
            "[[entry]]\nname = \"url\"\npurl = \"pkg:npm/url\"\npin = \"1.0.0\"\nupstream = \"https://github.com/acme/tools\"\n\n\
             [[entry]]\nname = \"owner\"\npurl = \"pkg:npm/owner\"\npin = \"1.0.0\"\nupstream = \"acme\"\n\n\
             [[entry]]\nname = \"cal\"\npurl = \"pkg:npm/cal\"\npin = \"1.0.0\"\ncalendar = \"yes\"\n\n\
             [[entry]]\nname = \"prefix\"\npurl = \"pkg:npm/prefix\"\npin = \"1.0.0\"\ntag_prefix = 5\n\n\
             [[entry]]\nname = \"jq\"\npurl = \"pkg:github/jqlang/jq\"\npin = \"1.7.1\"\n",
        );
        let unread: Vec<(&str, &str)> = deps
            .unread
            .iter()
            .map(|u| (u.location.as_str(), u.reason.as_str()))
            .collect();
        assert_eq!(unread.len(), 4, "{unread:?}");
        for (at, (name, says)) in [
            ("url", "https://github.com/acme/tools is not <owner>/<repo>"),
            ("owner", "acme is not <owner>/<repo>"),
            ("cal", "its calendar is \"yes\", not true or false"),
            ("prefix", "its tag_prefix is 5, not text"),
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(unread[at].0, format!("{PATH}#/entry/{name}"));
            assert!(unread[at].1.contains(says), "{unread:?}");
        }
        assert_eq!(deps.dependencies.len(), 1);
        assert_eq!(
            deps.dependencies[0].identity.to_string(),
            "pkg:github/jqlang/jq"
        );
    }

    #[test]
    fn sixty_six_an_entry_has_no_move() {
        let deps = read_text(
            "[[entry]]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\n",
        );
        let mise = &deps.dependencies[0];
        assert_eq!(
            crate::moves::describe_move(
                &mise.identity,
                &mise.declarations[0],
                "2026.11.9",
                &[],
                None
            ),
            None
        );
    }
}

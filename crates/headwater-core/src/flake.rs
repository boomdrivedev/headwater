//! The reading and moves of a Nix lock, and the Nix flake dependency
//! description over it. A Nix lock is `flake.lock`, or a lock of its form
//! such as `devenv.lock`: each input of its root, never one that follows
//! another's, is a declaration labelled by the input's name, its claims the
//! lines of the file beside it that give the input's URL. The pin is the
//! version the ref the lock records for the input spells as a tag; unknown
//! where that ref spells no version, as a branch does, or the input names a
//! revision or no ref. It reads the lock alone and evaluates no Nix.
//!
//! It also reads a tool's archive input: an input the lock records as
//! `flake: false`, of type `tarball` or `file`, at an `https` address with
//! no query or fragment that names a file of a tool's release, its tag
//! spelling a version as a ref does. The address has one of two forms, told
//! apart by its host:
//!
//! - on `github.com`, `/<owner>/<repo>/releases/download/<tag>/<file>`, a
//!   file of a GitHub release, whatever its name;
//! - on any other host, a path that ends `/<owner>/<repo>/<tag>/<file>`, as
//!   timber's registry serves a release's archive, its file named
//!   `<repo>-…`, or `<component>-…` for a component of the repository.
//!
//! A component is one that the repository's binding names, in the
//! `[[timber]]` entry that names the tool closest: so a registry's file may
//! be named for it, and a GitHub release's tag may have its prefix. The
//! input is a declaration of the tool, `pkg:github/<owner>/<repo>`, pinned
//! at the version its tag spells, with no revision, and its claims the
//! lines that hold the address from `/<owner>/<repo>/` on, so it is one
//! dependency with the tool's input on GitHub. Every other input not on
//! GitHub is unread, naming its type.
//!
//! The move of an input pinned at a tag to a release is one shell command:
//! a `sed` edit of each line that claims the input, from the ref the lock
//! records, or an archive's address's tag, to the release's tag, then the
//! profile's lock, which locks the changed input alone: `nix flake lock`
//! for a flake. Where the name of an archive's file holds the version, the
//! edit writes the new one there too. The inputs of one tool that are
//! pinned at a tag move by one such command, its edits those of each
//! ([`NixLock::describe_tag_moves`]). The move of an input not pinned at a tag, whose lock
//! records a revision, to a commit is the same edit from the revision the
//! input names to the commit, then the profile's lock; or, where the input
//! names a ref or none, the profile's update of the one input, which locks
//! it anew: `nix flake update <input>` for a flake.

use serde_json::Value;

use crate::config::Config;
use crate::declaration::{Declaration, Dependency, Deps, Input, Pin, Unread};
use crate::files::Files;
use crate::identity::Identity;
use crate::version::TagScheme;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "nix-flake";

/// A dependency description over a Nix lock: its profile's name, the lock
/// it reads, the file its claims are lines of, and how it locks an input
/// anew.
#[derive(Clone, Copy, Debug)]
pub struct NixLock {
    /// The profile's name in a binding and a report.
    pub profile: &'static str,
    /// The lock read, as `flake.lock`.
    pub lock: &'static str,
    /// The file whose lines give each input's URL, as `flake.nix`.
    pub claims: &'static str,
    /// The command that locks the input of the name given anew once its
    /// claims' lines are edited.
    pub relock: fn(&str) -> String,
    /// The command that locks the one input of the name given anew at its
    /// ref, or its repository's default branch where it names none.
    pub update: fn(&str) -> String,
}

/// The Nix flake profile: `flake.lock`, its claims in `flake.nix`, locked
/// by `nix flake lock`, which locks each changed input alone.
pub const FLAKE: NixLock = NixLock {
    profile: PROFILE,
    lock: "flake.lock",
    claims: "flake.nix",
    relock: nix_flake_lock,
    update: nix_flake_update,
};

fn nix_flake_lock(_input: &str) -> String {
    "nix flake lock".to_string()
}

fn nix_flake_update(input: &str) -> String {
    format!("nix flake update {input}")
}

/// What the flake profile reads of a repository state under no binding,
/// so it reads no archive input of a component.
pub fn read(files: &Files) -> Option<Deps> {
    FLAKE.read(files, &Config::default())
}

/// The move of a flake input to `version`, a release attested at `tags`.
pub fn describe_move(declaration: &Declaration, version: &str, tags: &[String]) -> Option<String> {
    FLAKE.describe_move(declaration, version, tags)
}

/// The address of the file that `declaration`, an archive input of a flake
/// or of devenv, names once it moves to `version`, a release attested at
/// `tags`; none of any other input, or where no attested tag spells a
/// version as a pin's does.
pub(crate) fn archive_at(
    declaration: &Declaration,
    version: &str,
    tags: &[String],
) -> Option<String> {
    let archive = Archive::of(&declaration.says)?;
    let tag = tag(declaration.tag_scheme.as_ref()?, version, tags)?;
    Some(archive.at(&tag).address)
}

impl NixLock {
    /// What the profile reads of a repository state from its tracked lock
    /// and claims file, as they stand, under the repository's `binding`,
    /// which names the component of a tool's archive; none where it tracks
    /// no lock, so that a repository that binds no description binds this
    /// one only where it tracks a lock.
    pub fn read(&self, files: &Files, binding: &Config) -> Option<Deps> {
        let lock = files.text(self.lock)?;
        let claims = files.text(self.claims);
        let claims = claims.as_deref();
        let parsed: Value = match serde_json::from_str(&lock) {
            Ok(value) => value,
            Err(error) => return Some(self.unparsed(format!("the lock does not parse: {error}"))),
        };
        let root_name = parsed.get("root").and_then(Value::as_str).unwrap_or("root");
        let Some(nodes) = parsed.get("nodes").and_then(Value::as_object) else {
            return Some(self.unparsed("the lock holds no nodes".to_string()));
        };
        let Some(inputs) = nodes
            .get(root_name)
            .and_then(|root| root.get("inputs"))
            .and_then(Value::as_object)
        else {
            return Some(
                self.unparsed(format!("the lock's root node {root_name} holds no inputs")),
            );
        };
        let mut deps = Deps::default();
        for (input, target) in inputs {
            // An input that follows another's names a path, a list: it is the
            // other's, and never a declaration of its own.
            let Some(node_name) = target.as_str() else {
                continue;
            };
            let location = format!("{}#/nodes/{node_name}", self.lock);
            let Some(node) = nodes.get(node_name) else {
                deps.unread.push(self.unread(
                    &location,
                    format!("the root's input {input} names no node {node_name}"),
                    None,
                ));
                continue;
            };
            match self.declaration(input, node, &location, claims, binding) {
                Ok((identity, declaration)) => deps.dependencies.push(Dependency {
                    identity,
                    declarations: vec![declaration],
                }),
                Err(reason) => deps
                    .unread
                    .push(self.unread(&location, reason, input_of(node))),
            }
        }
        Some(Deps::merge([deps]))
    }

    fn unparsed(&self, reason: String) -> Deps {
        Deps {
            dependencies: vec![],
            unread: vec![self.unread(self.lock, reason, None)],
        }
    }

    fn unread(&self, location: &str, reason: String, input: Option<Input>) -> Unread {
        Unread {
            description: self.profile.to_string(),
            location: location.to_string(),
            reason,
            input,
        }
    }

    fn declaration(
        &self,
        input: &str,
        node: &Value,
        location: &str,
        claims: Option<&str>,
        binding: &Config,
    ) -> Result<(Identity, Declaration), String> {
        let original = node
            .get("original")
            .ok_or_else(|| format!("the input {input} records no original reference"))?;
        let kind = text(original, "type").unwrap_or("unknown");
        if kind != "github" {
            if let Some(archive) = self.archive(node, original, kind, binding) {
                return Ok(self.archive_declaration(input, location, claims, &archive));
            }
            return Err(format!(
                "the input {input} is of type {kind}, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)"
            ));
        }
        let (Some(owner), Some(repo)) = (text(original, "owner"), text(original, "repo")) else {
            return Err(format!("the input {input} names no owner and repository"));
        };
        let identity = Identity::github(owner, repo);
        let reference = text(original, "ref");
        let revision = text(original, "rev");
        let says = match reference.or(revision) {
            Some(at) => format!("github:{owner}/{repo}/{at}"),
            None => format!("github:{owner}/{repo}"),
        };
        let (pin, tag_scheme) = match (reference, revision) {
            (Some(reference), _) => match TagScheme::of_ref(reference) {
                Some((scheme, version)) => (Pin::Known(version), Some(scheme)),
                None => (
                    Pin::Unknown(format!("the ref {reference} spells no version")),
                    None,
                ),
            },
            (None, Some(revision)) => (
                Pin::Unknown(format!(
                    "the input names the revision {revision}, not a tag"
                )),
                None,
            ),
            (None, None) => (Pin::Unknown("the input names no ref".to_string()), None),
        };
        Ok((
            identity.clone(),
            Declaration {
                description: self.profile.to_string(),
                location: location.to_string(),
                says,
                pin,
                label: Some(input.to_string()),
                tag_scheme,
                range: None,
                claims: self.claims(claims, owner, repo),
                upstream: Some(identity),
                registry: None,
                tool: None,
                revision: node
                    .get("locked")
                    .and_then(|locked| text(locked, "rev"))
                    .map(str::to_string),
            },
        ))
    }

    /// The archive input `node` records, where the node records
    /// `flake: false` and its original, of type `kind`, is a `tarball` or
    /// `file` at the address of a file of a release: one of the repository
    /// itself, or of the component that `binding` names for it.
    fn archive(
        &self,
        node: &Value,
        original: &Value,
        kind: &str,
        binding: &Config,
    ) -> Option<Archive> {
        if node.get("flake") != Some(&Value::Bool(false)) || !matches!(kind, "tarball" | "file") {
            return None;
        }
        let archive = Archive::of(text(original, "url")?)?;
        // The component is the one the timber lookup reads to find the
        // channel, so a file of a component reads where its channel can be
        // found.
        let component = binding
            .timber_for(&Identity::github(&archive.owner, &archive.repo))
            .and_then(|timber| timber.component.as_deref());
        archive.is_of(component).then_some(archive)
    }

    /// The declaration of the tool an archive input is a file of, pinned at
    /// the version its address's tag spells, with no revision, since an
    /// archive is no commit.
    fn archive_declaration(
        &self,
        input: &str,
        location: &str,
        claims: Option<&str>,
        archive: &Archive,
    ) -> (Identity, Declaration) {
        let identity = Identity::github(&archive.owner, &archive.repo);
        (
            identity.clone(),
            Declaration {
                description: self.profile.to_string(),
                location: location.to_string(),
                says: archive.address.clone(),
                pin: Pin::Known(archive.version.clone()),
                label: Some(input.to_string()),
                tag_scheme: Some(archive.scheme.clone()),
                range: None,
                claims: self.archive_claims(claims, archive),
                upstream: Some(identity),
                registry: None,
                tool: None,
                revision: None,
            },
        )
    }

    /// The move of `declaration`'s input to `version`, a release attested
    /// at `tags`. Pinned at a tag: the edits of [`NixLock::tag_edits`],
    /// then the profile's lock; none where there are none. Otherwise, see
    /// [`NixLock::move_to_commit`].
    pub fn describe_move(
        &self,
        declaration: &Declaration,
        version: &str,
        tags: &[String],
    ) -> Option<String> {
        if !matches!(declaration.pin, Pin::Known(_)) {
            return self.move_to_commit(declaration, version);
        }
        let edits = self.tag_edits(declaration, version, tags)?;
        self.edit_and_relock(declaration, &edits)
    }

    /// The one move of `declarations`, inputs of one dependency each pinned
    /// at a tag, to `version`, a release attested at `tags`: the edits of
    /// each, in order, then one lock, so that the inputs are locked together
    /// or not at all. Two alike are both kept, since an edit changes the
    /// first place it finds on its line, and two inputs may stand on one.
    /// None of no declaration; and the first that spells no edit, where one
    /// does not. It is for a profile whose lock names no input.
    pub fn describe_tag_moves<'a>(
        &self,
        declarations: &[&'a Declaration],
        version: &str,
        tags: &[String],
    ) -> Result<Option<String>, &'a Declaration> {
        let mut edits = Vec::new();
        for declaration in declarations {
            edits.extend(
                self.tag_edits(declaration, version, tags)
                    .ok_or(*declaration)?,
            );
        }
        match declarations.first() {
            None => Ok(None),
            Some(first) => self.edit_and_relock(first, &edits).ok_or(*first).map(Some),
        }
    }

    /// The edits that move `declaration`'s input, pinned at a tag, to
    /// `version`, a release attested at `tags`: one of each claim's line,
    /// from the ref the lock records, or an archive input's address's tag,
    /// to the release's tag, with the file's name where it holds the
    /// version. None where the input has no claim, where no attested tag
    /// spells a version as a pin's ref does, or where a name to edit holds
    /// what a command cannot.
    fn tag_edits(
        &self,
        declaration: &Declaration,
        version: &str,
        tags: &[String],
    ) -> Option<Vec<String>> {
        let scheme = declaration.tag_scheme.as_ref()?;
        let tag = tag(scheme, version, tags)?;
        if declaration.says.starts_with("github:") {
            // A known pin's ref holds no `/`, so it is the text after the
            // last one.
            let reference = declaration.says.rsplit('/').next()?;
            return self.edits(declaration, reference, &tag);
        }
        // An archive input says its address.
        let archive = Archive::of(&declaration.says)?;
        let moved = archive.at(&tag);
        if moved.file == archive.file {
            return self.edits(declaration, &archive.tag, &tag);
        }
        if !archive.file.chars().all(in_a_command) {
            return None;
        }
        let part = |of: &Archive| format!("{}/{}", of.tag, of.file);
        self.edits(declaration, &part(&archive), &part(&moved))
    }

    /// The move of an input not pinned at a tag, whose lock records a
    /// revision, to `commit`, forty hexadecimal digits: where the input
    /// names its revision, an edit of each claim's line from it to the
    /// commit, then the profile's lock; where it names a ref or none, the
    /// profile's update of the one input. None for any other version, for
    /// a lock that records no revision, and for a revision with no claim.
    fn move_to_commit(&self, declaration: &Declaration, commit: &str) -> Option<String> {
        if commit.len() != 40 || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        declaration.revision.as_ref()?;
        let input = declaration.label.as_deref()?;
        // `says` is `github:<owner>/<repo>`, then `/<ref>` or `/<rev>` where
        // the input names one; a revision is a commit's forty digits.
        let named = declaration
            .says
            .strip_prefix("github:")?
            .splitn(3, '/')
            .nth(2)
            .filter(|at| at.len() == 40 && at.bytes().all(|b| b.is_ascii_hexdigit()));
        match named {
            Some(revision) => {
                self.edit_and_relock(declaration, &self.edits(declaration, revision, commit)?)
            }
            None => Some((self.update)(input)),
        }
    }

    /// The edit of each of `declaration`'s claims' lines from `from` to
    /// `to`; none where it has no claim.
    fn edits(&self, declaration: &Declaration, from: &str, to: &str) -> Option<Vec<String>> {
        let pattern = escape(from);
        let edits: Vec<String> = declaration
            .claims
            .iter()
            .filter_map(|claim| claim.strip_prefix(self.claims)?.strip_prefix(':'))
            .map(|line| format!("-e '{line}s#([/=]){pattern}([^A-Za-z0-9._@+-]|$)#\\1{to}\\2#'"))
            .collect();
        (!edits.is_empty()).then_some(edits)
    }

    /// `edits` made in the claims file, then the profile's lock of
    /// `declaration`'s input.
    fn edit_and_relock(&self, declaration: &Declaration, edits: &[String]) -> Option<String> {
        let file = self.claims;
        let input = declaration.label.as_deref()?;
        Some(format!(
            "sed -i.orig -E {} {file} && rm {file}.orig && {}",
            edits.join(" "),
            (self.relock)(input)
        ))
    }

    /// The lines of the claims file that give the input's URL: each a place
    /// a move of the input changes, the declaration's claims.
    fn claims(&self, claims: Option<&str>, owner: &str, repo: &str) -> Vec<String> {
        let Some(claims) = claims else {
            return vec![];
        };
        let needle = format!("github:{owner}/{repo}").to_ascii_lowercase();
        claims
            .lines()
            .enumerate()
            .filter(|(_, line)| {
                let line = line.to_ascii_lowercase();
                line.match_indices(&needle).any(|(at, _)| {
                    // The repository's name ends there: `/`, a quote, a
                    // query, a space, or the line's end.
                    matches!(
                        line[at + needle.len()..].chars().next(),
                        None | Some('/' | '"' | '\'' | '?' | ' ' | '\t')
                    )
                })
            })
            .map(|(n, _)| format!("{}:{}", self.claims, n + 1))
            .collect()
    }

    /// The lines of the claims file that hold an archive input's address
    /// from `/<owner>/<repo>/` on as the lock records it, read with regard
    /// to case: the claims file may write `tarball+https://` where the lock
    /// records `https://`, and a registry's path may tell case apart. A line
    /// that goes on, as `cli-linux-musl` does past `cli-linux`, names
    /// another file.
    fn archive_claims(&self, claims: Option<&str>, archive: &Archive) -> Vec<String> {
        let Some(claims) = claims else {
            return vec![];
        };
        claims
            .lines()
            .enumerate()
            .filter(|(_, line)| {
                line.match_indices(&archive.tail).any(|(at, tail)| {
                    !line[at + tail.len()..]
                        .chars()
                        .next()
                        .is_some_and(in_a_command)
                })
            })
            .map(|(n, _)| format!("{}:{}", self.claims, n + 1))
            .collect()
    }
}

fn text<'a>(value: &'a Value, field: &str) -> Option<&'a str> {
    value.get(field).and_then(Value::as_str)
}

/// The input of a lock's node: the type its original records, the
/// original as a flake reference, and the locked reference where it is
/// another; none where it records no original, or the original gives no
/// reference.
fn input_of(node: &Value) -> Option<Input> {
    let original = node.get("original")?;
    let address = reference(original)?;
    let locked = node
        .get("locked")
        .and_then(reference)
        .filter(|locked| *locked != address);
    Some(Input {
        kind: text(original, "type")?.to_string(),
        address,
        locked,
    })
}

/// A reference of a lock's node as a flake reference: `<type>:<owner>/
/// <repo>[/<ref>]` on GitHub, GitLab and SourceHut, `flake:<id>[/<ref>]`
/// for an indirect one, `path:<path>` for a path, and its URL for any
/// other; none where it lacks what its type needs.
fn reference(node: &Value) -> Option<String> {
    let kind = text(node, "type")?;
    let at = |base: String| match text(node, "ref").or_else(|| text(node, "rev")) {
        Some(at) => format!("{base}/{at}"),
        None => base,
    };
    match kind {
        "github" | "gitlab" | "sourcehut" => {
            let (owner, repo) = (text(node, "owner")?, text(node, "repo")?);
            Some(at(format!("{kind}:{owner}/{repo}")))
        }
        "indirect" => {
            let id = text(node, "id")?;
            Some(match text(node, "ref") {
                Some(reference) => format!("flake:{id}/{reference}"),
                None => format!("flake:{id}"),
            })
        }
        "path" => text(node, "path").map(|path| format!("path:{path}")),
        _ => text(node, "url").map(str::to_string),
    }
}

/// The host whose addresses have the form of a GitHub release's file.
const GITHUB: &str = "github.com";

/// A tool's archive input's address, read: a file of a GitHub release, or a
/// file as timber's registry serves a release's archive.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Archive {
    /// The address as the lock records it.
    address: String,
    owner: String,
    repo: String,
    /// The tag, as the address writes it.
    tag: String,
    /// The scheme the tag spells its version under, as a ref's.
    scheme: TagScheme,
    /// The version the tag spells.
    version: String,
    /// The file the address names, its last part.
    file: String,
    /// The address from `/<owner>/<repo>/` on.
    tail: String,
    /// Whether it is a file of a GitHub release.
    on_github: bool,
}

impl Archive {
    /// The archive `address` names: an `https` address with no query or
    /// fragment, on `github.com` of the path
    /// `/<owner>/<repo>/releases/download/<tag>/<file>` and no other, and on
    /// any other host of a path that ends `/<owner>/<repo>/<tag>/<file>`,
    /// its tag spelling a version as a ref does; none for any other address.
    /// Whose file it is is [`Archive::is_of`]'s to judge.
    fn of(address: &str) -> Option<Archive> {
        let rest = address.strip_prefix("https://")?;
        if rest.contains(['?', '#']) {
            return None;
        }
        let (host, path) = rest.split_once('/')?;
        let on_github = host.eq_ignore_ascii_case(GITHUB);
        let parts: Vec<&str> = path.split('/').collect();
        let (owner, repo, tag, file) = match parts[..] {
            [owner, repo, "releases", "download", tag, file] if on_github => {
                (owner, repo, tag, file)
            }
            [.., owner, repo, tag, file] if !on_github => (owner, repo, tag, file),
            _ => return None,
        };
        if [owner, repo, tag, file].iter().any(|part| part.is_empty()) {
            return None;
        }
        let (scheme, version) = TagScheme::of_ref(tag)?;
        let tail = if on_github {
            format!("/{path}")
        } else {
            format!("/{owner}/{repo}/{tag}/{file}")
        };
        Some(Archive {
            address: address.to_string(),
            owner: owner.to_string(),
            repo: repo.to_string(),
            tag: tag.to_string(),
            scheme,
            version,
            file: file.to_string(),
            tail,
            on_github,
        })
    }

    /// Whether the file is one of the repository itself, or of its component
    /// `component`. A registry's file says so by its name. A GitHub
    /// release's file has any name, so its tag says so: a prefix other than
    /// `v` is a component's.
    fn is_of(&self, component: Option<&str>) -> bool {
        if self.on_github {
            let prefix = self.scheme.prefix.as_str();
            return matches!(prefix, "" | "v") || component == Some(component_of(prefix));
        }
        self.named_for(&self.repo) || component.is_some_and(|component| self.named_for(component))
    }

    /// Whether the file is named for `name`, a repository or a component:
    /// `<name>-…`.
    fn named_for(&self, name: &str) -> bool {
        self.file
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('-'))
    }

    /// The archive at `tag`, a tag that spells a version: its address with
    /// that tag, and with the new version at each place in the file's name
    /// that holds the old one, each as its tag writes it.
    fn at(&self, tag: &str) -> Archive {
        let file = with_version(&self.file, written(&self.tag), written(tag));
        let moved = |text: &str| {
            let end = format!("{}/{}", self.tag, self.file);
            let start = text.strip_suffix(&end).unwrap_or(text);
            format!("{start}{tag}/{file}")
        };
        let (scheme, version) = TagScheme::of_ref(tag)
            .unwrap_or_else(|| (self.scheme.clone(), written(tag).to_string()));
        Archive {
            address: moved(&self.address),
            tail: moved(&self.tail),
            tag: tag.to_string(),
            scheme,
            version,
            file,
            ..self.clone()
        }
    }
}

/// The component that a tag's `prefix` names: `cli` of `cli-v`, `cli@` or
/// `cli_`.
fn component_of(prefix: &str) -> &str {
    let name = prefix.strip_suffix('v').unwrap_or(prefix);
    name.strip_suffix(['-', '_', '.', '@']).unwrap_or(name)
}

/// The version as `tag` writes it: all of it from its first digit on.
fn written(tag: &str) -> &str {
    tag.find(|c: char| c.is_ascii_digit())
        .map_or("", |at| &tag[at..])
}

/// `name` with `to` at each place that holds the version `from`, and not a
/// longer number: no digit stands on either side, and no `.` with a digit
/// past it.
fn with_version(name: &str, from: &str, to: &str) -> String {
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    // Whether the text that `beside` gives, going away from the place,
    // makes a longer number of it.
    let goes_on = |mut beside: Box<dyn Iterator<Item = char> + '_>| match beside.next() {
        Some('.') => digit(beside.next()),
        next => digit(next),
    };
    let mut moved = String::with_capacity(name.len());
    let mut done = 0;
    for (at, held) in name
        .match_indices(from)
        .filter(|(_, held)| !held.is_empty())
    {
        let end = at + held.len();
        if goes_on(Box::new(name[..at].chars().rev())) || goes_on(Box::new(name[end..].chars())) {
            continue;
        }
        moved.push_str(&name[done..at]);
        moved.push_str(to);
        done = end;
    }
    moved.push_str(&name[done..]);
    moved
}

/// Whether a file's name may hold `c` where the name stands in a command:
/// neither the shell nor the expression reads it as more than text.
fn in_a_command(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '~' | '%' | '@' | '-')
}

/// The tag of the release at `version` that the input moves to: the one
/// `scheme` spells, where a lookup attests it, and otherwise the first
/// attested tag that spells a version as a pin's ref does, since a lookup
/// may read a tag without the scheme's `v`.
fn tag(scheme: &TagScheme, version: &str, tags: &[String]) -> Option<String> {
    let spelled = scheme.tag_of(version);
    if tags.contains(&spelled) {
        return Some(spelled);
    }
    tags.iter()
        .find(|tag| TagScheme::of_ref(tag).is_some())
        .cloned()
}

/// The ref as an extended regular expression that matches it alone: a
/// ref's `.` and `+` escaped, its other characters none that the
/// expression reads.
fn escape(reference: &str) -> String {
    let mut escaped = String::with_capacity(reference.len());
    for c in reference.chars() {
        if matches!(c, '.' | '+') {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCK: &str = FLAKE.lock;
    const NIX: &str = FLAKE.claims;

    const LOCK_TEXT: &str = r#"{
      "nodes": {
        "sluice": {"locked": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "rev": "f16039c"},
                   "original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.97.2"}},
        "nixpkgs": {"original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "ref": "nixos-unstable"}},
        "pinned": {"original": {"type": "github", "owner": "plannotator", "repo": "herdr-annotate", "rev": "a9973b4"}},
        "rex": {"original": {"type": "tarball", "url": "https://example.invalid/rex.tar.gz"}},
        "nixpkgs_2": {"original": {"type": "github", "owner": "NixOS", "repo": "nixpkgs"}},
        "root": {"inputs": {"sluice": "sluice", "nixpkgs": "nixpkgs", "pinned": "pinned", "rex": "rex",
                            "followed": ["sluice", "nixpkgs"]}}
      },
      "root": "root",
      "version": 7
    }"#;

    const NIX_TEXT: &str = "{\n  inputs = {\n    sluice.url = \"github:boomdrivedev/sluice/v0.97.2\";\n    sluice-extra.url = \"github:boomdrivedev/sluice-extra\";\n  };\n}\n";

    fn read_fixture() -> Deps {
        read(&Files::inline([(LOCK, LOCK_TEXT), (NIX, NIX_TEXT)])).unwrap()
    }

    /// The declaration of the input `name`, which the lock records at
    /// `reference` on `boomdrivedev/<name>`, where `flake.nix` gives its URL
    /// on each of `lines` and holds blank lines between.
    fn input(name: &str, reference: &str, lines: &[usize]) -> Declaration {
        let last = lines.iter().copied().max().unwrap_or(0);
        let nix: String = (1..=last)
            .map(|n| {
                if lines.contains(&n) {
                    format!("    {name}.url = \"github:boomdrivedev/{name}/{reference}\";\n")
                } else {
                    "\n".to_string()
                }
            })
            .collect();
        recorded(name, reference, &nix)
    }

    /// The declaration of the input `name`, which the lock records at
    /// `reference` on `boomdrivedev/<name>`, read beside `nix` as `flake.nix`.
    fn recorded(name: &str, reference: &str, nix: &str) -> Declaration {
        let node = serde_json::json!({"original": {
            "type": "github", "owner": "boomdrivedev", "repo": name, "ref": reference
        }});
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE
            .declaration(name, &node, &location, Some(nix), &Config::default())
            .unwrap()
            .1
    }

    fn tags(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|t| (*t).to_string()).collect()
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_tag_ref_on_one_line() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(
            describe_move(&sluice, "0.97.5", &tags(&["v0.97.5"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\1v0.97.5\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_prefixed_tag_on_two_lines() {
        let cli = input("cli", "cli-v1.2.3", &[4, 9]);
        assert_eq!(
            describe_move(&cli, "1.3.0", &tags(&["cli-v1.3.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '4s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' -e '9s#([/=])cli-v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1cli-v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_a_ref_with_build_metadata() {
        let tool = input("tool", "v2.0.0+nix.1", &[7]);
        assert_eq!(
            describe_move(&tool, "2.1.0", &tags(&["v2.1.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '7s#([/=])v2\.0\.0\+nix\.1([^A-Za-z0-9._@+-]|$)#\1v2.1.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_to_a_tag_of_another_spelling() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(
            describe_move(&sluice, "0.98.0", &tags(&["0.98.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '3s#([/=])v0\.97\.2([^A-Za-z0-9._@+-]|$)#\10.98.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn sixty_six_a_flake_input_moves_to_the_schemes_tag_among_others() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        let spelled = describe_move(&sluice, "0.97.5", &tags(&["0.97.5", "v0.97.5"])).unwrap();
        assert!(spelled.contains(r"#\1v0.97.5\2#"), "{spelled}");
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_at_a_branch() {
        let nixpkgs = input("nixpkgs", "nixos-unstable", &[2]);
        assert_eq!(describe_move(&nixpkgs, "1.0.0", &tags(&["v1.0.0"])), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_named_on_no_line() {
        let nix = "{\n  inputs.sluice = {\n    type = \"github\";\n    owner = \"boomdrivedev\";\n    repo = \"sluice\";\n    ref = \"v0.97.2\";\n  };\n}\n";
        let sluice = recorded("sluice", "v0.97.2", nix);
        assert!(sluice.claims.is_empty());
        assert_eq!(describe_move(&sluice, "0.97.5", &tags(&["v0.97.5"])), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_with_no_tag_attested() {
        let sluice = input("sluice", "v0.97.2", &[3]);
        assert_eq!(describe_move(&sluice, "0.97.5", &[]), None);
    }

    #[test]
    fn sixty_six_a_flake_input_has_no_move_to_a_tag_a_ref_cannot_spell() {
        let cli = input("cli", "cli-v1.2.3", &[4]);
        assert_eq!(describe_move(&cli, "1.3.0", &tags(&["cli/v1.3.0"])), None);
    }

    const AT: &str = "3713d3138a934704e357f70c646e2c693f96c8ba";
    const HEAD: &str = "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9";

    /// The declaration of the input `name` on `boomdrivedev/<name>`, whose
    /// original names `at` as its `ref` or `rev` by `field`, locked at
    /// `AT`, read beside `nix` as `flake.nix`.
    fn on_branch(name: &str, field: &str, at: &str, nix: &str) -> Declaration {
        let node = serde_json::json!({
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": name, "rev": AT},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": name, field: at}
        });
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE
            .declaration(name, &node, &location, Some(nix), &Config::default())
            .unwrap()
            .1
    }

    /// `flake.nix` naming `url` on line 12.
    fn nix_at_line_12(url: &str) -> String {
        format!("{{\n{}    schemas.url = \"{url}\";\n}}\n", "\n".repeat(10))
    }

    #[test]
    fn branch_pin_move_a_flake_revision_moves_by_its_claims() {
        let nix = nix_at_line_12(&format!("github:boomdrivedev/schemas/{AT}"));
        let schemas = on_branch("schemas", "rev", AT, &nix);
        assert_eq!(schemas.claims, ["flake.nix:12"]);
        assert_eq!(
            describe_move(&schemas, HEAD, &[]).as_deref(),
            Some(
                r"sed -i.orig -E -e '12s#([/=])3713d3138a934704e357f70c646e2c693f96c8ba([^A-Za-z0-9._@+-]|$)#\11a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn branch_pin_move_a_flake_branch_moves_by_nix_flake_update() {
        let nix = nix_at_line_12("github:boomdrivedev/schemas/stable");
        let schemas = on_branch("schemas", "ref", "stable", &nix);
        assert_eq!(
            describe_move(&schemas, HEAD, &[]).as_deref(),
            Some("nix flake update schemas")
        );
    }

    #[test]
    fn branch_pin_move_a_flake_branch_moved_to_a_version_spells_none() {
        let nixpkgs = on_branch(
            "nixpkgs",
            "ref",
            "nixos-unstable",
            "    nixpkgs.url = \"github:boomdrivedev/nixpkgs/nixos-unstable\";\n",
        );
        assert_eq!(describe_move(&nixpkgs, "25.05", &tags(&["25.05"])), None);
        // A lock that records no revision spells no move to a commit.
        let unlocked = input("nixpkgs", "nixos-unstable", &[2]);
        assert_eq!(describe_move(&unlocked, HEAD, &[]), None);
    }

    #[test]
    fn branch_pin_move_a_flake_revision_on_no_line_spells_none() {
        let nix = format!("{{\n  inputs.schemas = {{\n    type = \"github\";\n    owner = \"boomdrivedev\";\n    repo = \"schemas\";\n    rev = \"{AT}\";\n  }};\n}}\n");
        let schemas = on_branch("schemas", "rev", AT, &nix);
        assert!(schemas.claims.is_empty());
        assert_eq!(describe_move(&schemas, HEAD, &[]), None);
    }

    #[test]
    fn c2_a_tag_ref_is_the_pin_and_its_prefix_the_scheme() {
        let deps = read_fixture();
        let sluice = deps
            .dependencies
            .iter()
            .find(|d| d.identity.to_string() == "pkg:github/boomdrivedev/sluice")
            .unwrap();
        let declaration = &sluice.declarations[0];
        assert_eq!(declaration.pin, Pin::Known("0.97.2".into()));
        assert_eq!(declaration.label.as_deref(), Some("sluice"));
        assert_eq!(declaration.tag_scheme.as_ref().unwrap().prefix, "v");
        assert_eq!(declaration.claims, vec!["flake.nix:3".to_string()]);
        assert_eq!(declaration.location, "flake.lock#/nodes/sluice");
    }

    /// The declaration of the input `name` on `boomdrivedev/<name>`, which
    /// the lock records at the ref `reference` and the locked `rev`.
    fn locked(name: &str, reference: &str, rev: &str) -> Declaration {
        let node = serde_json::json!({
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": name, "rev": rev},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": name, "ref": reference}
        });
        let location = format!("{LOCK}#/nodes/{name}");
        FLAKE
            .declaration(name, &node, &location, None, &Config::default())
            .unwrap()
            .1
    }

    #[test]
    fn dependency_channel_an_input_on_a_branch_carries_its_locked_revision() {
        let schemas = locked(
            "schemas",
            "stable",
            "1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9",
        );
        assert!(matches!(&schemas.pin, Pin::Unknown(why) if why.contains("stable")));
        assert_eq!(
            schemas.revision.as_deref(),
            Some("1a77e0c4d2b3f6a7e8c9d0b1a2f3e4d5c6b7a8f9")
        );
    }

    #[test]
    fn dependency_channel_an_input_at_a_tag_carries_its_locked_revision() {
        let sluice = locked(
            "sluice",
            "v0.97.2",
            "5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f",
        );
        assert_eq!(sluice.pin, Pin::Known("0.97.2".into()));
        assert_eq!(
            sluice.revision.as_deref(),
            Some("5b1f0a2e3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f")
        );
        // A node the lock records no locked `rev` of carries none.
        assert_eq!(input("sluice", "v0.97.2", &[3]).revision, None);
    }

    #[test]
    fn three_a_branch_or_a_revision_is_an_unknown_pin() {
        let deps = read_fixture();
        let pins: Vec<(String, Pin)> = deps
            .dependencies
            .iter()
            .map(|d| (d.identity.to_string(), d.pin()))
            .collect();
        assert!(pins.iter().any(|(id, pin)| id == "pkg:github/nixos/nixpkgs"
            && matches!(pin, Pin::Unknown(w) if w.contains("nixos-unstable"))));
        assert!(pins
            .iter()
            .any(|(id, pin)| id == "pkg:github/plannotator/herdr-annotate"
                && matches!(pin, Pin::Unknown(w) if w.contains("revision"))));
    }

    #[test]
    fn one_another_type_is_unread_naming_its_type_and_a_follow_is_none() {
        let deps = read_fixture();
        assert_eq!(deps.dependencies.len(), 3);
        assert_eq!(deps.unread.len(), 1);
        assert!(deps.unread[0].reason.contains("type tarball"));
    }

    #[test]
    fn one_a_lock_that_does_not_parse_is_unread() {
        let deps = read(&Files::inline([(LOCK, "{ not json")])).unwrap();
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread[0].location, "flake.lock");
        assert!(read(&Files::inline([(NIX, NIX_TEXT)])).is_none());
        assert_eq!(deps.unread[0].input, None);
    }

    /// The unread declarations of a lock whose root holds the input `name`
    /// at `node` alone.
    fn unread_alone(name: &str, node: serde_json::Value) -> Vec<Unread> {
        let lock = serde_json::json!({
            "nodes": {name: node, "root": {"inputs": {name: name}}},
            "root": "root", "version": 7
        });
        read(&Files::inline([(LOCK, lock.to_string().as_str())]))
            .unwrap()
            .unread
    }

    #[test]
    fn repository_scope_a_tarball_input_gives_its_type_and_address() {
        let url = "https://pkgs.superlogical.com/rex/nix/preview/0.1.0-preview.14.tar.gz";
        let unread = unread_alone(
            "rex",
            serde_json::json!({
                "flake": false,
                "locked": {"type": "tarball", "url": url, "narHash": "sha256-x"},
                "original": {"type": "tarball", "url": url}
            }),
        );
        assert_eq!(unread.len(), 1);
        assert_eq!(unread[0].location, "flake.lock#/nodes/rex");
        assert!(unread[0].reason.contains("type tarball"));
        assert_eq!(unread[0].input, Some(Input::new("tarball", url)));
    }

    #[test]
    fn repository_scope_an_indirect_input_gives_its_locked_address() {
        let unread = unread_alone(
            "nixpkgs",
            serde_json::json!({
                "locked": {"type": "github", "owner": "NixOS", "repo": "nixpkgs", "rev": "0a1b2c3d"},
                "original": {"type": "indirect", "id": "nixpkgs"}
            }),
        );
        assert_eq!(
            unread[0].input,
            Some(Input {
                kind: "indirect".into(),
                address: "flake:nixpkgs".into(),
                locked: Some("github:NixOS/nixpkgs/0a1b2c3d".into()),
            })
        );
    }

    #[test]
    fn repository_scope_an_input_with_no_reference_gives_no_input() {
        let unread = unread_alone("odd", serde_json::json!({"original": {"type": "tarball"}}));
        assert_eq!(unread[0].input, None);
        let unread = unread_alone("odd", serde_json::json!({"locked": {"type": "tarball"}}));
        assert!(unread[0].reason.contains("records no original"));
        assert_eq!(unread[0].input, None);
    }

    /// The address on timber's registry of flume's archive for `system` at
    /// `tag`.
    fn flume_archive(tag: &str, system: &str) -> String {
        format!("https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/{tag}/flume-{system}.tar.gz")
    }

    /// The node Nix records for a `flake = false` input at the archive
    /// `url`, of type `tarball`.
    fn archive_node(url: &str) -> Value {
        serde_json::json!({
            "flake": false,
            "locked": {"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": url},
            "original": {"type": "tarball", "url": url}
        })
    }

    /// A lock whose root names each of `inputs`, each at the node of its
    /// name.
    fn lock_of(inputs: &[(&str, Value)]) -> String {
        let mut nodes = serde_json::Map::new();
        let mut root = serde_json::Map::new();
        for (name, node) in inputs {
            nodes.insert((*name).to_string(), node.clone());
            root.insert((*name).to_string(), Value::String((*name).to_string()));
        }
        nodes.insert("root".to_string(), serde_json::json!({"inputs": root}));
        serde_json::json!({"nodes": nodes, "root": "root", "version": 7}).to_string()
    }

    /// What the flake description reads of `lock` beside `nix`.
    fn read_lock(lock: &str, nix: &str) -> Deps {
        read(&Files::inline([(LOCK, lock), (NIX, nix)])).unwrap()
    }

    /// The one declaration of the input `name` that `deps` holds.
    fn declared<'a>(deps: &'a Deps, name: &str) -> &'a Declaration {
        deps.dependencies
            .iter()
            .flat_map(|d| &d.declarations)
            .find(|d| d.label.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no declaration {name}: {deps:?}"))
    }

    /// What the flake description reads of the one input `name` at `node`,
    /// which must be unread: its reason.
    fn unread_reason(name: &str, node: Value) -> String {
        let deps = read_lock(&lock_of(&[(name, node)]), "");
        assert!(deps.dependencies.is_empty(), "{:?}", deps.dependencies);
        assert_eq!(deps.unread.len(), 1, "{:?}", deps.unread);
        assert_eq!(deps.unread[0].location, format!("{LOCK}#/nodes/{name}"));
        deps.unread[0].reason.clone()
    }

    /// `flake.nix` holding each of `lines`' text on its line, and blank
    /// lines between.
    fn nix_with(lines: &[(usize, String)]) -> String {
        let last = lines.iter().map(|(n, _)| *n).max().unwrap_or(0);
        (1..=last)
            .map(|n| {
                lines
                    .iter()
                    .find(|(at, _)| *at == n)
                    .map_or_else(|| "\n".to_string(), |(_, text)| format!("{text}\n"))
            })
            .collect()
    }

    /// The line of `flake.nix` that gives `url`, as a `flake = false`
    /// input's attribute set writes it.
    fn url_line(url: &str) -> String {
        format!("      url = \"{url}\";")
    }

    #[test]
    fn archive_input_flumes_archive_is_a_declaration_of_flume() {
        let url = flume_archive("v0.56.0", "aarch64-darwin");
        let deps = read_lock(
            &lock_of(&[("flume-aarch64-darwin", archive_node(&url))]),
            "",
        );
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        assert_eq!(deps.dependencies.len(), 1);
        let flume = &deps.dependencies[0];
        assert_eq!(flume.identity.to_string(), "pkg:github/boomdrivedev/flume");
        let declaration = &flume.declarations[0];
        assert_eq!(
            declaration.location,
            "flake.lock#/nodes/flume-aarch64-darwin"
        );
        assert_eq!(declaration.label.as_deref(), Some("flume-aarch64-darwin"));
        assert_eq!(
            declaration.says,
            "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/flume/v0.56.0/flume-aarch64-darwin.tar.gz"
        );
        assert_eq!(declaration.description, "nix-flake");
        assert_eq!(
            declaration
                .upstream
                .as_ref()
                .map(ToString::to_string)
                .as_deref(),
            Some("pkg:github/boomdrivedev/flume")
        );
    }

    #[test]
    fn archive_input_is_pinned_at_its_tag_with_no_revision() {
        let url = flume_archive("v0.56.0", "aarch64-darwin");
        let deps = read_lock(
            &lock_of(&[("flume-aarch64-darwin", archive_node(&url))]),
            "",
        );
        let declaration = declared(&deps, "flume-aarch64-darwin");
        assert_eq!(declaration.pin, Pin::Known("0.56.0".into()));
        assert_eq!(declaration.tag_scheme.as_ref().unwrap().prefix, "v");
        assert_eq!(declaration.revision, None);
    }

    #[test]
    fn archive_input_an_address_naming_no_version_is_unread() {
        let reason = unread_reason(
            "flume-aarch64-darwin",
            archive_node(&flume_archive("latest", "aarch64-darwin")),
        );
        assert!(reason.contains("type tarball"), "{reason}");
    }

    #[test]
    fn archive_input_claims_are_the_lines_of_its_address() {
        let darwin = flume_archive("v0.56.0", "aarch64-darwin");
        let linux = flume_archive("v0.56.0", "x86_64-linux");
        let nix = nix_with(&[(44, url_line(&darwin)), (52, url_line(&linux))]);
        let deps = read_lock(
            &lock_of(&[
                ("flume-aarch64-darwin", archive_node(&darwin)),
                ("flume-x86_64-linux", archive_node(&linux)),
            ]),
            &nix,
        );
        assert_eq!(
            declared(&deps, "flume-aarch64-darwin").claims,
            ["flake.nix:44"]
        );
        assert_eq!(
            declared(&deps, "flume-x86_64-linux").claims,
            ["flake.nix:52"]
        );
    }

    /// The node Nix records for `flume` on GitHub at the ref `reference`.
    fn flume_source(reference: &str) -> Value {
        serde_json::json!({
            "locked": {"type": "github", "owner": "boomdrivedev", "repo": "flume", "rev": AT},
            "original": {"type": "github", "owner": "boomdrivedev", "repo": "flume", "ref": reference}
        })
    }

    /// A lock of flume's source at `source` and its archives for
    /// `aarch64-darwin`, `aarch64-linux` and `x86_64-linux` at the tags of
    /// `archives`, in the order of their names, as Nix writes them.
    fn flume_lock(source: &str, archives: [&str; 3]) -> String {
        let systems = ["aarch64-darwin", "aarch64-linux", "x86_64-linux"];
        let names: Vec<String> = systems.iter().map(|s| format!("flume-{s}")).collect();
        let mut inputs = vec![("flume", flume_source(source))];
        for ((name, system), tag) in names.iter().zip(systems).zip(archives) {
            inputs.push((name.as_str(), archive_node(&flume_archive(tag, system))));
        }
        lock_of(&inputs)
    }

    #[test]
    fn archive_input_one_dependency_of_the_source_and_three_archives() {
        let deps = read_lock(&flume_lock("v0.56.0", ["v0.56.0"; 3]), "");
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        assert_eq!(deps.dependencies.len(), 1);
        let flume = &deps.dependencies[0];
        assert_eq!(flume.identity.to_string(), "pkg:github/boomdrivedev/flume");
        let labels: Vec<&str> = flume
            .declarations
            .iter()
            .filter_map(|d| d.label.as_deref())
            .collect();
        assert_eq!(
            labels,
            [
                "flume",
                "flume-aarch64-darwin",
                "flume-aarch64-linux",
                "flume-x86_64-linux"
            ]
        );
        assert_eq!(flume.pin(), Pin::Known("0.56.0".into()));
    }

    #[test]
    fn archive_input_one_dependency_pinned_at_an_archive_left_behind() {
        let deps = read_lock(
            &flume_lock("v0.57.0", ["v0.57.0", "v0.56.0", "v0.57.0"]),
            "",
        );
        assert_eq!(deps.dependencies.len(), 1);
        let flume = &deps.dependencies[0];
        assert_eq!(flume.declarations.len(), 4);
        assert_eq!(
            declared(&deps, "flume-aarch64-linux").pin,
            Pin::Known("0.56.0".into())
        );
        assert_eq!(flume.pin(), Pin::Known("0.56.0".into()));
    }

    /// The declaration of `flume-aarch64-darwin` at `v0.56.0`, read beside
    /// `nix` as `flake.nix`.
    fn flume_darwin(nix: &str) -> Declaration {
        let url = flume_archive("v0.56.0", "aarch64-darwin");
        let deps = read_lock(
            &lock_of(&[("flume-aarch64-darwin", archive_node(&url))]),
            nix,
        );
        declared(&deps, "flume-aarch64-darwin").clone()
    }

    #[test]
    fn archive_input_move_to_a_tag_attested() {
        let url = flume_archive("v0.56.0", "aarch64-darwin");
        let darwin = flume_darwin(&nix_with(&[(44, url_line(&url))]));
        assert_eq!(darwin.claims, ["flake.nix:44"]);
        assert_eq!(
            describe_move(&darwin, "0.57.0", &tags(&["v0.57.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '44s#([/=])v0\.56\.0([^A-Za-z0-9._@+-]|$)#\1v0.57.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn archive_input_move_with_no_tag_attested_is_none() {
        let url = flume_archive("v0.56.0", "aarch64-darwin");
        let darwin = flume_darwin(&nix_with(&[(44, url_line(&url))]));
        assert_eq!(darwin.claims, ["flake.nix:44"]);
        assert_eq!(describe_move(&darwin, "0.57.0", &[]), None);
    }

    #[test]
    fn archive_input_move_named_on_no_line_is_none() {
        let other = flume_archive("v0.56.0", "x86_64-linux");
        let darwin = flume_darwin(&nix_with(&[(52, url_line(&other))]));
        assert!(darwin.claims.is_empty(), "{:?}", darwin.claims);
        assert_eq!(describe_move(&darwin, "0.57.0", &tags(&["v0.57.0"])), None);
    }

    #[test]
    fn archive_input_a_tarball_read_as_a_flake_is_unread() {
        let mut node = archive_node(&flume_archive("v0.56.0", "aarch64-darwin"));
        node.as_object_mut().unwrap().remove("flake");
        let reason = unread_reason("flume-aarch64-darwin", node);
        assert!(reason.contains("type tarball"), "{reason}");
    }

    /// The address on timber's registry of the closed `boomdrive` binary
    /// for `aarch64-darwin` at `tag`: a file of boomdrive-cloud's component
    /// `boomdrive`, named for the component, not the repository.
    fn closed_binary(tag: &str) -> String {
        format!("https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/{tag}/boomdrive-aarch64-darwin.tar.gz")
    }

    /// The binding that names boomdrive-cloud for timber's `stable` of the
    /// component `boomdrive`.
    const CLOUD_ON_STABLE: &str = "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"boomdrive\"\n";

    /// What the flake description reads of `lock` beside `nix` under the
    /// binding `binding`, the text of `.config/headwater.toml`.
    fn read_bound(lock: &str, nix: &str, binding: &str) -> Deps {
        FLAKE
            .read(
                &Files::inline([(LOCK, lock), (NIX, nix)]),
                &Config::parse(binding).unwrap(),
            )
            .unwrap()
    }

    #[test]
    fn component_archive_the_closed_binary_is_a_pin_of_boomdrive_cloud() {
        let url = closed_binary("boomdrive-v1.4.0");
        let deps = read_bound(
            &lock_of(&[("boomdrive-aarch64-darwin", archive_node(&url))]),
            "",
            CLOUD_ON_STABLE,
        );
        assert!(deps.unread.is_empty(), "{:?}", deps.unread);
        assert_eq!(deps.dependencies.len(), 1);
        let cloud = &deps.dependencies[0];
        assert_eq!(
            cloud.identity.to_string(),
            "pkg:github/boomdrivedev/boomdrive-cloud"
        );
        let declaration = &cloud.declarations[0];
        assert_eq!(
            declaration.location,
            "flake.lock#/nodes/boomdrive-aarch64-darwin"
        );
        assert_eq!(
            declaration.label.as_deref(),
            Some("boomdrive-aarch64-darwin")
        );
        assert_eq!(declaration.says, url);
        assert_eq!(declaration.pin, Pin::Known("1.4.0".into()));
        assert_eq!(
            declaration.tag_scheme.as_ref().unwrap().prefix,
            "boomdrive-v"
        );
        assert_eq!(declaration.revision, None);
    }

    /// Each binding that names no component `boomdrive` for
    /// boomdrive-cloud leaves the closed binary unread, naming its type.
    #[test]
    fn component_archive_a_component_the_binding_does_not_name_is_unread() {
        let cases = [
            ("no entry", ""),
            (
                "a [[timber]] entry with no component",
                "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\n",
            ),
            (
                "a [[timber]] entry of another component",
                "[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"control-plane\"\n",
            ),
            (
                "a [[git]] entry",
                "[[git]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nbranch = \"main\"\n",
            ),
        ];
        let url = closed_binary("boomdrive-v1.4.0");
        let lock = lock_of(&[("boomdrive-aarch64-darwin", archive_node(&url))]);
        for (case, binding) in cases {
            let deps = read_bound(&lock, "", binding);
            assert!(
                deps.dependencies.is_empty(),
                "{case}: {:?}",
                deps.dependencies
            );
            let reasons: Vec<&str> = deps.unread.iter().map(|u| u.reason.as_str()).collect();
            assert_eq!(
                reasons,
                ["the input boomdrive-aarch64-darwin is of type tarball, and only an input the lock records on GitHub, or a tool's archive at its release's address, has an identity (C.2)"],
                "{case}"
            );
        }
    }

    #[test]
    fn component_archive_moves_from_its_tag() {
        let url = closed_binary("boomdrive-v1.4.0");
        let deps = read_bound(
            &lock_of(&[("boomdrive-aarch64-darwin", archive_node(&url))]),
            &nix_with(&[(60, url_line(&url))]),
            CLOUD_ON_STABLE,
        );
        let closed = declared(&deps, "boomdrive-aarch64-darwin");
        assert_eq!(closed.claims, ["flake.nix:60"]);
        assert_eq!(
            describe_move(closed, "1.5.0", &tags(&["boomdrive-v1.5.0"])).as_deref(),
            Some(
                r"sed -i.orig -E -e '60s#([/=])boomdrive-v1\.4\.0([^A-Za-z0-9._@+-]|$)#\1boomdrive-v1.5.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    /// The address of the file `file` of the release of `acme/<repo>` at
    /// `tag` on GitHub.
    fn release_file(repo: &str, tag: &str, file: &str) -> String {
        format!("https://github.com/acme/{repo}/releases/download/{tag}/{file}")
    }

    /// The binding that names `pkg:github/acme/<repo>` for timber's
    /// `stable`, of `component` where one is given.
    fn on_stable(repo: &str, component: Option<&str>) -> String {
        let component = component.map_or_else(String::new, |c| format!("component = \"{c}\"\n"));
        format!("[[timber]]\nidentities = [\"pkg:github/acme/{repo}\"]\nchannel = \"stable\"\n{component}")
    }

    /// The one input `cli` at `url`, read under `binding`: its identity and
    /// declaration, or why it is unread.
    fn read_one(url: &str, binding: &str) -> Result<(String, Declaration), String> {
        let nix = nix_with(&[(9, url_line(url))]);
        let deps = read_bound(&lock_of(&[("cli", archive_node(url))]), &nix, binding);
        assert_eq!(deps.dependencies.len() + deps.unread.len(), 1, "{deps:?}");
        match deps.dependencies.first() {
            Some(d) => Ok((d.identity.to_string(), d.declarations[0].clone())),
            None => Err(deps.unread[0].reason.clone()),
        }
    }

    #[test]
    fn release_file_is_a_pin_of_its_repository() {
        let url = release_file("cli", "v1.2.3", "cli-x86_64-linux.tar.gz");
        let (identity, cli) = read_one(&url, "").unwrap();
        assert_eq!(identity, "pkg:github/acme/cli");
        assert_eq!(cli.location, "flake.lock#/nodes/cli");
        assert_eq!(cli.label.as_deref(), Some("cli"));
        assert_eq!(cli.says, url);
        assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
        assert_eq!(cli.tag_scheme.as_ref().unwrap().prefix, "v");
        assert_eq!(cli.revision, None);
        assert_eq!(cli.claims, ["flake.nix:9"]);
    }

    /// The name of a release's file is not asked, whatever component the
    /// binding names, and the same file on a registry, whose name says whose
    /// it is, reads by its own form.
    #[test]
    fn release_file_has_any_name() {
        for (file, binding) in [
            ("linux-amd64.zip", String::new()),
            ("cli-x86_64-linux.tar.gz", on_stable("cli", Some("server"))),
        ] {
            let read = read_one(&release_file("cli", "v1.2.3", file), &binding);
            let (identity, cli) = read.unwrap_or_else(|why| panic!("{file}: {why}"));
            assert_eq!(identity, "pkg:github/acme/cli");
            assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
        }
        let registry =
            |file: &str| format!("https://registry.acme.example/acme/main/acme/cli/v1.2.3/{file}");
        let (identity, cli) = read_one(&registry("cli-x86_64-linux.tar.gz"), "").unwrap();
        assert_eq!(identity, "pkg:github/acme/cli");
        assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
        read_one(&registry("linux-amd64.zip"), "").unwrap_err();
    }

    #[test]
    fn release_file_of_a_component_reads_under_its_binding() {
        for (tag, prefix) in [
            ("cli-v1.2.3", "cli-v"),
            ("cli@1.2.3", "cli@"),
            ("cli_1.2.3", "cli_"),
        ] {
            let url = release_file("tools", tag, "cli-x86_64-linux.tar.gz");
            let read = read_one(&url, &on_stable("tools", Some("cli")));
            let (identity, cli) = read.unwrap_or_else(|why| panic!("{tag}: {why}"));
            assert_eq!(identity, "pkg:github/acme/tools");
            assert_eq!(cli.pin, Pin::Known("1.2.3".into()));
            assert_eq!(cli.tag_scheme.unwrap().prefix, prefix);
        }
    }

    #[test]
    fn release_file_of_an_unnamed_component_is_unread() {
        let url = release_file("tools", "cli-v1.2.3", "cli-x86_64-linux.tar.gz");
        let on_a_branch =
            "[[git]]\nidentities = [\"pkg:github/acme/tools\"]\nbranch = \"main\"\n".to_string();
        for binding in [
            String::new(),
            on_stable("tools", None),
            on_stable("tools", Some("server")),
            on_a_branch,
        ] {
            let reason = read_one(&url, &binding).expect_err(&binding);
            assert!(reason.contains("type tarball"), "{reason}");
        }
    }

    #[test]
    fn release_file_at_another_github_address_is_unread() {
        for path in [
            "acme/cli/releases/latest/download/cli-x86_64-linux.tar.gz",
            "acme/cli/archive/refs/tags/v1.2.3.tar.gz",
            "acme/cli/releases/download/v1.2.3/cli-x86_64-linux.tar.gz?raw=1",
            "acme/cli/releases/download/v1.2.3/cli/cli-x86_64-linux.tar.gz",
            "acme/cli/releases/download/nightly/cli-x86_64-linux.tar.gz",
            // The form of a registry's address.
            "acme/cli/v1.2.3/cli-x86_64-linux.tar.gz",
        ] {
            let reason = read_one(&format!("https://github.com/{path}"), "").expect_err(path);
            assert!(reason.contains("type tarball"), "{path}: {reason}");
        }
    }

    #[test]
    fn release_file_claims_are_the_lines_of_its_address() {
        let linux = release_file("cli", "v1.2.3", "cli-linux");
        let musl = release_file("cli", "v1.2.3", "cli-linux-musl");
        let nix = nix_with(&[
            (9, url_line(&format!("file+{linux}"))),
            (13, url_line(&musl)),
        ]);
        let lock = lock_of(&[
            ("linux", archive_node(&linux)),
            ("musl", archive_node(&musl)),
        ]);
        let deps = read_lock(&lock, &nix);
        assert_eq!(declared(&deps, "linux").claims, ["flake.nix:9"]);
        assert_eq!(declared(&deps, "musl").claims, ["flake.nix:13"]);
    }

    /// The move of the one input at `url`, claimed at `flake.nix:9`, to
    /// 1.3.0 at `v1.3.0`.
    fn moved(url: &str) -> Option<String> {
        let (_, cli) = read_one(url, "").unwrap();
        assert_eq!(cli.claims, ["flake.nix:9"]);
        describe_move(&cli, "1.3.0", &tags(&["v1.3.0"]))
    }

    #[test]
    fn release_file_moves_at_its_tag() {
        assert_eq!(
            moved(&release_file("cli", "v1.2.3", "cli-x86_64-linux.tar.gz")).as_deref(),
            Some(
                r"sed -i.orig -E -e '9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
    }

    #[test]
    fn file_name_moves_with_its_version() {
        let url = release_file("cli", "v1.2.3", "cli-1.2.3-x86_64-linux.tar.gz");
        assert_eq!(
            moved(&url).as_deref(),
            Some(
                r"sed -i.orig -E -e '9s#([/=])v1\.2\.3/cli-1\.2\.3-x86_64-linux\.tar\.gz([^A-Za-z0-9._@+-]|$)#\1v1.3.0/cli-1.3.0-x86_64-linux.tar.gz\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
        assert_eq!(
            Archive::of(&url).unwrap().at("v1.3.0"),
            Archive::of(&release_file(
                "cli",
                "v1.3.0",
                "cli-1.3.0-x86_64-linux.tar.gz"
            ))
            .unwrap()
        );
        for (name, at) in [
            ("cli_v1.2.3_1.2.3.zip", "cli_v1.3.0_1.3.0.zip"),
            ("1.2.3", "1.3.0"),
        ] {
            assert_eq!(with_version(name, "1.2.3", "1.3.0"), at);
        }
    }

    #[test]
    fn file_name_keeps_a_longer_number() {
        assert_eq!(
            moved(&release_file("cli", "v1.2.3", "cli-11.2.30.tar.gz")).as_deref(),
            Some(
                r"sed -i.orig -E -e '9s#([/=])v1\.2\.3([^A-Za-z0-9._@+-]|$)#\1v1.3.0\2#' flake.nix && rm flake.nix.orig && nix flake lock"
            )
        );
        for name in ["cli-0.1.2.3", "cli-1.2.3.4", "cli-1.2.31", "cli-21.2.3"] {
            assert_eq!(with_version(name, "1.2.3", "1.3.0"), name);
        }
    }

    #[test]
    fn file_name_no_command_can_hold_spells_no_move() {
        for name in [
            "cli-1.2.3-$(id).tar.gz",
            "cli-1.2.3-'a.zip",
            "cli-1.2.3-&.zip",
        ] {
            assert_eq!(moved(&release_file("cli", "v1.2.3", name)), None, "{name}");
        }
    }
}

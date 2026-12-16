//! The container image description: the image each `FROM` of every tracked
//! Dockerfile names, read line by line, as `pkg:docker/<namespace>/<name>`,
//! Docker Hub's official images under `library` and another registry's host
//! leading the namespace, pinned at the tag it names. `FROM scratch` and a
//! `FROM` naming an earlier stage are none.

use crate::declaration::{Declaration, Dependency, Deps, Pin, Unread};
use crate::files::{self, Files};
use crate::identity::Identity;
use crate::reading::Types;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "container-images";

/// The Package URL types of the identities it can declare: an image.
pub const TYPES: Types = Types::Of(&["docker"]);

/// Whether a file's name is a Dockerfile's.
fn is_dockerfile(name: &str) -> bool {
    matches!(name, "Dockerfile" | "Containerfile")
        || name.starts_with("Dockerfile.")
        || name.ends_with(".Dockerfile")
}

/// What the profile reads of every tracked Dockerfile; none where the
/// checkout tracks none, so that a repository that binds no description
/// binds this one only where it recognises a file.
pub fn read(files: &Files) -> Option<Deps> {
    let dockerfiles: Vec<&str> = files
        .paths()
        .filter(|path| is_dockerfile(files::file_name(path)))
        .collect();
    if dockerfiles.is_empty() {
        return None;
    }
    let mut deps = Deps::default();
    for path in dockerfiles {
        let Some(text) = files.text(path) else {
            continue;
        };
        let mut stages: Vec<String> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let mut words = line.split_whitespace();
            if !words.next().is_some_and(|w| w.eq_ignore_ascii_case("FROM")) {
                continue;
            }
            let mut words = words.skip_while(|w| w.starts_with("--"));
            let Some(reference) = words.next() else {
                continue;
            };
            let earlier = stages.contains(&reference.to_ascii_lowercase());
            if let (Some(as_), Some(stage)) = (words.next(), words.next()) {
                if as_.eq_ignore_ascii_case("AS") {
                    stages.push(stage.to_ascii_lowercase());
                }
            }
            if earlier || reference.eq_ignore_ascii_case("scratch") {
                continue;
            }
            let location = format!("{path}:{}", n + 1);
            match image(reference) {
                Ok((identity, pin)) => deps.dependencies.push(Dependency {
                    identity,
                    declarations: vec![Declaration {
                        description: PROFILE.to_string(),
                        location,
                        says: reference.to_string(),
                        pin,
                        label: Some(label(reference).to_string()),
                        tag_scheme: None,
                        range: None,
                        claims: vec![],
                        upstream: None,
                        registry: None,
                        tool: None,
                        revision: None,
                    }],
                }),
                Err(reason) => deps.unread.push(Unread {
                    description: PROFILE.to_string(),
                    location,
                    reason,
                }),
            }
        }
    }
    Some(Deps::merge([deps]))
}

/// The image a reference names as written, its tag and digest cut off.
pub fn label(reference: &str) -> &str {
    let named = reference.split('@').next().unwrap_or(reference);
    let last = named.rfind('/').map_or(0, |at| at + 1);
    match named[last..].find(':') {
        Some(at) => &named[..last + at],
        None => named,
    }
}

/// An image reference's identity and pin: the tag as written, or unknown
/// where it names no tag, `latest` or a digest alone; an error where it
/// names a build argument.
pub fn image(reference: &str) -> Result<(Identity, Pin), String> {
    if let Some(at) = reference.find('$') {
        let argument = reference[at + 1..]
            .trim_start_matches('{')
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .next()
            .unwrap_or_default();
        return Err(format!(
            "{reference} names the build argument {argument}, whose value the description does not read"
        ));
    }
    let (named, digest) = match reference.split_once('@') {
        Some((named, digest)) => (named, Some(digest)),
        None => (reference, None),
    };
    let last = named.rfind('/').map_or(0, |at| at + 1);
    let (path, tag) = match named[last..].split_once(':') {
        Some((_, tag)) => (
            &named[..last + named[last..].find(':').unwrap_or(0)],
            Some(tag),
        ),
        None => (named, None),
    };
    let mut segments: Vec<&str> = path.split('/').collect();
    let host = (segments.len() > 1
        && (segments[0].contains(['.', ':']) || segments[0] == "localhost"))
        .then(|| segments.remove(0));
    let host =
        host.filter(|h| !matches!(*h, "docker.io" | "index.docker.io" | "registry-1.docker.io"));
    if host.is_none() && segments.len() == 1 {
        segments.insert(0, "library");
    }
    let path = host
        .into_iter()
        .chain(segments)
        .collect::<Vec<_>>()
        .join("/")
        .to_ascii_lowercase();
    let identity = Identity::parse(&format!("pkg:docker/{path}"))
        .filter(|i| i.namespace().is_some())
        .ok_or_else(|| format!("{reference} names no image"))?;
    let pin = match (tag, digest) {
        (Some("latest"), _) => Pin::Unknown(format!("{reference} names latest, not one version")),
        (Some(tag), _) => Pin::Known(tag.to_string()),
        (None, Some(digest)) => {
            Pin::Unknown(format!("{reference} names the digest {digest}, not a tag"))
        }
        (None, None) => Pin::Unknown(format!("{reference} names no tag, and so latest")),
    };
    Ok((identity, pin))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_files(files: &[(&str, &str)]) -> Deps {
        read(&Files::inline(files.iter().copied())).unwrap()
    }

    fn find<'a>(deps: &'a Deps, identity: &str) -> &'a Dependency {
        deps.dependencies
            .iter()
            .find(|d| d.identity.to_string() == identity)
            .unwrap_or_else(|| panic!("{identity} is not read: {deps:?}"))
    }

    #[test]
    fn c2_two_stages() {
        let deps = read_files(&[(
            "Dockerfile",
            "FROM rust:1.83.0 AS build\nRUN cargo build\n\n\n\n\n\n\nFROM build\nFROM scratch\n",
        )]);
        assert_eq!(deps.dependencies.len(), 1);
        let rust = &find(&deps, "pkg:docker/library/rust").declarations[0];
        assert_eq!(rust.location, "Dockerfile:1");
        assert_eq!(rust.label.as_deref(), Some("rust"));
        assert_eq!(rust.pin, Pin::Known("1.83.0".into()));
    }

    #[test]
    fn c2_docker_hub_and_another_registry() {
        let deps = read_files(&[
            (
                "web/Dockerfile.prod",
                "FROM --platform=linux/amd64 node:22.11.0\n",
            ),
            ("base.Dockerfile", "from ghcr.io/acme/base:1.2.0\n"),
        ]);
        find(&deps, "pkg:docker/library/node");
        find(&deps, "pkg:docker/ghcr.io/acme/base");
    }

    #[test]
    fn one_a_build_argument_is_unread() {
        let deps = read_files(&[("Containerfile", "ARG BASE_IMAGE\nFROM ${BASE_IMAGE}\n")]);
        assert!(deps.dependencies.is_empty());
        assert_eq!(deps.unread[0].location, "Containerfile:2");
        assert!(deps.unread[0].reason.contains("BASE_IMAGE"));
    }

    #[test]
    fn three_no_tag_and_a_digest() {
        let deps = read_files(&[(
            "Dockerfile",
            "FROM debian\nFROM alpine@sha256:1e42bbe2508154c9126d48c2b8a75420c3544343bf86fd041fb7527e017a4b4a\nFROM node:latest\n",
        )]);
        assert!(
            matches!(find(&deps, "pkg:docker/library/debian").pin(), Pin::Unknown(why) if why.contains("latest"))
        );
        assert!(
            matches!(find(&deps, "pkg:docker/library/alpine").pin(), Pin::Unknown(why) if why.contains("sha256:1e42"))
        );
        assert!(
            matches!(find(&deps, "pkg:docker/library/node").pin(), Pin::Unknown(why) if why.contains("latest"))
        );
    }

    #[test]
    fn sixty_six_an_image_has_no_move() {
        let deps = read_files(&[("Dockerfile", "FROM node:22.11.0\n")]);
        let node = find(&deps, "pkg:docker/library/node");
        assert_eq!(
            crate::moves::describe_move(
                &node.identity,
                &node.declarations[0],
                "22.12.0",
                &[],
                None
            ),
            None
        );
    }
}

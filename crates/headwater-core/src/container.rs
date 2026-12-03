//! The container image description (C.2; design D3): the image each
//! `FROM` names, as `pkg:docker/<namespace>/<name>`, Docker Hub's official
//! images under `library` and another registry's host leading the
//! namespace, pinned at the tag it names.

use crate::declaration::Pin;
use crate::identity::Identity;

/// The profile's name in a binding and a report.
pub const PROFILE: &str = "container-images";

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

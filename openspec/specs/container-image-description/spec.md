# container-image-description Specification

## Purpose
The container image dependency description (C.2): the image each `FROM`
of a tracked Dockerfile names, as a `pkg:docker` identity, pinned at the
tag it names.

## Requirements

### Requirement: Each FROM of a Dockerfile

The description SHALL read each `FROM` of every file the checkout tracks
named `Dockerfile` or `Containerfile`, or whose name begins `Dockerfile.`
or ends `.Dockerfile`, located at `<path>:<line>` and labelled by the
image as written. `FROM scratch` and a `FROM` naming an earlier stage
SHALL be no declaration (40, 53, C.2).

#### Scenario: Two stages

- **WHEN** a Dockerfile holds `FROM rust:1.83.0 AS build` on line 1 and `FROM build` on line 9
- **THEN** `rust` is declared at `Dockerfile:1`, and line 9 is no declaration

### Requirement: An image's identity

An image SHALL have the identity `pkg:docker/<namespace>/<name>`: Docker
Hub's official images under the namespace `library`, and an image of
another registry with the registry's host leading its namespace. A `FROM`
whose image names a build argument SHALL be unread, naming the argument
(1, 2, C.2).

#### Scenario: Docker Hub and another registry

- **WHEN** Dockerfiles name `node:22.11.0` and `ghcr.io/acme/base:1.2.0`
- **THEN** their identities are `pkg:docker/library/node` and `pkg:docker/ghcr.io/acme/base`

#### Scenario: A build argument

- **WHEN** a Dockerfile names `FROM ${BASE_IMAGE}`
- **THEN** it is unread, naming `BASE_IMAGE`

### Requirement: The pin is the tag named

The pin SHALL be the tag the `FROM` names, as written. An image named
with no tag, with `latest`, or by its digest alone SHALL have an unknown
pin, saying what it names (3, C.2).

#### Scenario: No tag and a digest

- **WHEN** Dockerfiles name `debian` and `alpine@sha256:1e42bbe2508154c9126d48c2b8a75420c3544343bf86fd041fb7527e017a4b4a`
- **THEN** both pins are unknown, the first naming `latest` and the second the digest

### Requirement: An image has no move

An image's move SHALL be none; a fixer moves the `FROM` line the
declaration names (26, 66, C.2).

#### Scenario: Moving node

- **WHEN** the move of `pkg:docker/library/node` to `22.12.0` is asked for
- **THEN** there is none

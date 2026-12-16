# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0](https://github.com/fleetingbytes/transmission-cli-extra/releases/tag/v0.1.0) - 2026-12-16

### Added

- *(cli)* accept the RPC URL from TRANSMISSION_RPC_URL
- *(errors)* hint at wrong credentials when the RPC response cannot be decoded
- *(auth)* read RPC credentials from environment and config file
- *(cli)* add -U/--url option
- git last active torrent data
- get torrent names

### Fixed

- *(build)* import the renamed library crate in the binary

### Other

- add the BSD 2-Clause LICENSE file
- add release-plz workflow to publish to crates.io
- add test workflow
- *(cargo)* add crates.io package metadata
- *(adr)* record how the RPC URL and credentials are resolved
- *(cli)* keep the --url help to the URL
- *(cli)* let clap read TRANSMISSION_RPC_URL so --help shows it
- *(logging)* drop the log file and log to stderr controlled by RUST_LOG
- [**breaking**] rename the executable to transmission-cli-extra
- *(readme)* add README with URL, credential and config file documentation
- clean up CLI, errors and leftover debug output
- fix project descrpition
- update packages

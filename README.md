# transmission-cli-extra

`transmission-cli-extra` is a small command-line client for the
[Transmission](https://transmissionbt.com/) RPC interface. It implements
features that `transmission-remote` does not offer.

## Installation

```sh
cargo install --git https://github.com/fleetingbytes/transmission-cli-extra --branch master
```

## Usage

```text
transmission-cli-extra [OPTIONS] <COMMAND>
```

| Command | Description |
| ------- | ----------- |
| `last-activity` | Prints the ID, name and activity date of the torrent with the most recent activity. |
| `generate <SHELL>` | Prints a completion file for `bash`, `elvish`, `fish`, `nushell`, `power-shell` or `zsh`. |

| Option | Description |
| ------ | ----------- |
| `-U`, `--url <URL>` | Transmission RPC URL. |
| `-h`, `--help` | Prints help. |
| `-V`, `--version` | Prints the version. |

```sh
transmission-cli-extra last-activity
transmission-cli-extra --url http://192.168.50.11:9091/transmission/rpc last-activity
transmission-cli-extra generate zsh > _transmission-cli-extra
```

## RPC URL

The RPC URL is taken from the first of these sources that sets it:

1. the `-U`/`--url` option,
2. the `TRANSMISSION_RPC_URL` environment variable,
3. the `url` key of the configuration file,
4. the default `http://127.0.0.1:9091/transmission/rpc`.

## RPC credentials

If the Transmission RPC server requires authentication, the user name and
password are sent with HTTP basic authentication. Each of them is taken from
the first of these sources that sets it:

1. the environment variables `TRANSMISSION_RPC_USER` and
   `TRANSMISSION_RPC_PASSWORD`,
2. the `user` and `password` keys of the configuration file.

If neither source sets a user name or a password, no credentials are sent.
There is deliberately no command-line option for the password, because
command-line arguments are visible to other users in the process list.

## Configuration file

The configuration file is optional and uses the TOML format. The program never
creates it. Its location depends on the platform:

| Platform | Path |
| -------- | ---- |
| Linux, FreeBSD | `$XDG_CONFIG_HOME/transmission-cli-extra/config.toml`, or `~/.config/transmission-cli-extra/config.toml` if `XDG_CONFIG_HOME` is unset |
| macOS | `~/Library/Application Support/transmission-cli-extra/config.toml` |
| Windows | `%APPDATA%\transmission-cli-extra\config\config.toml` |

All keys are optional:

```toml
url = "http://192.168.50.11:9091/transmission/rpc"
user = "transmission"
password = "<your RPC password>"
```

If the file contains a password, make it readable only by its owner, for
example with `chmod 600 ~/.config/transmission-cli-extra/config.toml`.

## Logging

Log output goes to standard error. Its level is controlled only by the
`RUST_LOG` environment variable, for example `RUST_LOG=debug` or
`RUST_LOG=trace`. When `RUST_LOG` is unset, only errors are logged. RPC
credentials are never logged, even with `RUST_LOG=debug` or `RUST_LOG=trace`.

## Contributing

We use [Conventional Commits](https://www.conventionalcommits.org/) for commit
messages. This enables automatic semantic versioning and changelog generation
via [release-plz](https://release-plz.dev/).

Examples:

- `feat(cli): add support for ...` (minor bump)
- `fix(config): handle ...` (patch bump)
- `feat!: breaking change` (major bump)
- `chore: update dependencies`

### CI/CD

- Pushes and PRs to `master` run CI (fmt, clippy, tests, build).
- On push to `master`, release-plz creates/updates a release PR with the
  version bump and changelog, and publishes unpublished versions to crates.io.

Set the `CARGO_REGISTRY_TOKEN` repository secret (with `publish-new` and
`publish-update` scopes) for publishing. For first-time publishes of new
crates, you may need to publish manually once before trusted publishing can be
fully used.

See the [release-plz quickstart](https://release-plz.dev/docs/github/quickstart)
for more details, including enabling workflow permissions to create PRs.

## Decisions

Design decisions are recorded in [docs/decisions.md](docs/decisions.md).

## License

BSD-2-Clause

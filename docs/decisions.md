# Decisions

Short records of choices that shape the repository. Newest last. Change a
decision by adding a new entry that supersedes the old one.

## ADR-0001: Resolving the RPC URL and the RPC credentials

*2026-12-16, accepted*

- **Context.** The program talks to a Transmission RPC server. It needs the
  server's URL and, if the server requires authentication, a user name and a
  password. Earlier, the URL came only from the `TURL` environment variable,
  and there was no way to pass credentials.
- **Decision: RPC URL.** The URL is taken from the first of these sources that
  sets it:
  1. `-U`/`--url`,
  2. the `TRANSMISSION_RPC_URL` environment variable,
  3. the `url` key of the configuration file,
  4. the default `http://127.0.0.1:9091/transmission/rpc`.

  clap resolves `-U`/`--url` and `TRANSMISSION_RPC_URL` itself (`env =
  "TRANSMISSION_RPC_URL"`), so `--help` shows `[env: TRANSMISSION_RPC_URL=]`.
  The old `TURL` variable is gone.
- **Decision: RPC credentials.** The user name and password are taken, each on
  its own, from `TRANSMISSION_RPC_USER` and `TRANSMISSION_RPC_PASSWORD`, or
  else from the `user` and `password` keys of the configuration file. They are
  sent with HTTP basic authentication. There is deliberately no command-line
  option for the password, because command-line arguments are visible to other
  users in the process list. The `--url` help text describes only the URL; the
  credentials are documented in the README.
- **Decision: configuration file.** The file is TOML and is read with `confy`.
  Its platform-specific location comes from `directories::ProjectDirs`:
  - Linux and FreeBSD: `$XDG_CONFIG_HOME/transmission-cli-extra/config.toml`,
    or `~/.config/transmission-cli-extra/config.toml`,
  - macOS: `~/Library/Application Support/transmission-cli-extra/config.toml`,
  - Windows: `%APPDATA%\transmission-cli-extra\config\config.toml`.

  confy 2 is not used to find the location, because it uses `etcetera` and
  places the file under `~/.config` on every platform. The program never
  creates the file, so it never writes a file that contains a password. A
  missing file means the defaults. All keys (`url`, `user`, `password`) are
  optional.
- **Accepted edge case.** An explicit empty `--url ''` skips
  `TRANSMISSION_RPC_URL` and falls through to the configuration file or the
  default, because clap treats it as a value given on the command line. This
  is accepted (Sven, 2026-12-16) as an odd input that is not worth extra code.
- **Consequences.** Empty values count as unset everywhere else. Users can see
  in `--help` that `TRANSMISSION_RPC_URL` is supported. A configuration file
  that contains a password should be readable only by its owner.

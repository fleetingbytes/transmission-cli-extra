//! Library behind the `transmission-cli-extra` binary of `transmission-cli-extra`.

#![deny(missing_docs)]
mod cli;
mod config;
mod error;
mod run;

pub use error::Error;
pub use run::run;
use transmission_rpc::{
    types::BasicAuth,
    types::{RpcResponse, Torrent, TorrentGetField, Torrents},
    TransClient,
};

/// Alias for Errors in Transmission RPC
pub type Result<T> = std::result::Result<T, Error>;

/// Prints the torrent with the most recent activity date, using `cli_url` if given.
pub(crate) async fn print_last_active_torrent_details(cli_url: Option<&str>) -> Result<()> {
    let settings = config::settings(cli_url)?;
    let url = settings.url.parse()?;
    let mut client = match settings.credentials {
        Some(credentials) => TransClient::with_auth(
            url,
            BasicAuth {
                user: credentials.user,
                password: credentials.password,
            },
        ),
        None => TransClient::new(url),
    };

    let fields = Some(vec![
        TorrentGetField::Id,
        TorrentGetField::Name,
        TorrentGetField::ActivityDate,
    ]);

    let res: RpcResponse<Torrents<Torrent>> = client.torrent_get(fields, None).await?;
    if !res.is_ok() {
        return Err(Error::RpcResult(res.result));
    }
    let last_active = res
        .arguments
        .torrents
        .iter()
        .filter_map(|t| {
            let date = t.activity_date?;
            let id = t.id?;
            let name = t.name.as_ref()?;
            Some((date, id, name.clone()))
        })
        .max_by_key(|(date, _, _)| *date);

    match last_active {
        Some((date, id, name)) => {
            println!("Last active torrent:");
            println!("ID: {:?}", id);
            println!("Name: {}", name);
            println!("Activity date: {}", date);
        }
        None => {
            println!("No torrents with activity information found.");
        }
    }
    Ok(())
}

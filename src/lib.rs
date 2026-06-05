//! Transmission RPC library.

#![deny(missing_docs)]
mod cli;
mod error;
mod run;

pub use error::Error;
pub use run::run;
use transmission_rpc::{TransClient, types::{RpcResponse, Torrent, Torrents, TorrentGetField}};

/// Alias for Errors in Transmission RPC
pub type Result<T> = std::result::Result<T, Error>;

/// Some public function
pub async fn do_stuff() -> Result<()> {
    let url = std::env::var("TURL")?;
    let mut client = TransClient::new(url.parse()?);

    let fields = Some(vec![
        TorrentGetField::Id,
        TorrentGetField::Name,
        TorrentGetField::ActivityDate,
    ]);

    let res: RpcResponse<Torrents<Torrent>> = client.torrent_get(fields, None).await?;
    let names: Vec<&String> = res
        .arguments
        .torrents
        .iter()
        .map(|it| it.name.as_ref().unwrap())
        .collect();
    println!("{:?}", names);
    Ok(())
}

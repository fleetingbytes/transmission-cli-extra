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

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    /// Serves one canned HTTP response per connection and returns the URL to reach it.
    async fn serve(response: &'static str) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf).await;
                let _ = stream.write_all(response.as_bytes()).await;
                let _ = stream.shutdown().await;
            }
        });
        format!("http://{addr}/transmission/rpc")
    }

    async fn torrent_get_error(url: String) -> Error {
        let mut client = TransClient::new(url.parse().unwrap());
        let result: std::result::Result<RpcResponse<Torrents<Torrent>>, _> =
            client.torrent_get(None, None).await;
        Error::from(result.expect_err("request should fail"))
    }

    #[tokio::test]
    async fn unauthorized_response_gets_credentials_hint() {
        // Transmission answers failed authentication with 401 and an HTML body.
        let url = serve(
            "HTTP/1.1 401 Unauthorized\r\nContent-Type: text/html\r\nContent-Length: 13\r\nConnection: close\r\n\r\n<h1>401</h1>\n",
        )
        .await;
        let error = torrent_get_error(url).await;
        assert_eq!(
            error.to_string(),
            "Transmission RPC request failed: error decoding response body"
        );
        assert_eq!(error.hint(), Some(error::CREDENTIALS_HINT));
    }

    #[tokio::test]
    async fn connection_error_gets_no_hint() {
        // Bind and drop a listener to get a port that refuses connections.
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let error = torrent_get_error(format!("http://{addr}/transmission/rpc")).await;
        assert_eq!(error.hint(), None);
    }

    #[test]
    fn other_errors_get_no_hint() {
        assert_eq!(Error::RpcResult("failed".to_string()).hint(), None);
        assert_eq!(Error::NoDirectory("nowhere".to_string()).hint(), None);
    }
}

//! A galaxy server: one running instance is one galaxy.
//!
//! It accepts players over WebSocket (one JSON message per text frame; the native game and the
//! browser speak it alike), tells each who else is aboard and where they walk, and remembers, in `data/<galaxy id>.json`, where each one stands aboard
//! Everlasting Encounter and which quests they have done.
//!
//!     mmo-server [--host 0.0.0.0] [--port 7777] [--galaxy-id milky-0] [--seed 1234] [--data data]
//!
//! Deployed, it listens on the loopback only (`--host 127.0.0.1`), behind Apache, which carries
//! `wss://<host>/project-mmo/ws` to it (docs/deploy.md).

mod galaxy;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{SinkExt, StreamExt};
use mmo_protocol::{
    ClientMessage, DEFAULT_PORT, PROTOCOL_VERSION, ServerMessage, Welcome, decode, encode,
    is_valid_name,
};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, broadcast};
use tokio_tungstenite::tungstenite::Message;

use galaxy::Galaxy;

struct Options {
    host: String,
    port: u16,
    galaxy_id: String,
    seed: u64,
    data: PathBuf,
}

fn options() -> Result<Options> {
    let mut options = Options {
        host: "0.0.0.0".into(),
        port: DEFAULT_PORT,
        galaxy_id: "galaxy-0".into(),
        seed: 0x5EED_0001,
        data: PathBuf::from("data"),
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--host" => options.host = value()?,
            "--port" => options.port = value()?.parse()?,
            "--galaxy-id" => options.galaxy_id = value()?,
            "--seed" => options.seed = value()?.parse()?,
            "--data" => options.data = value()?.into(),
            other => anyhow::bail!("unknown option {other}"),
        }
    }
    Ok(options)
}

#[tokio::main]
async fn main() -> Result<()> {
    let options = options()?;
    let galaxy = Galaxy::load_or_create(&options.data, &options.galaxy_id, options.seed)?;
    println!(
        "galaxy {} ({}), {} player(s) known",
        galaxy.info.name,
        galaxy.info.id,
        galaxy.player_count()
    );
    let galaxy = Arc::new(Mutex::new(galaxy));
    // What is passed on to everyone connected (changes to the station, who comes, moves and
    // goes): from which connection, and the message.
    let (news, _) = broadcast::channel::<News>(4096);

    // Saved every few seconds when something changed, and once more on Ctrl+C.
    let saver = galaxy.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(5));
        loop {
            tick.tick().await;
            if let Err(error) = saver.lock().await.save_if_dirty() {
                eprintln!("saving the galaxy failed: {error:#}");
            }
        }
    });

    let listener = TcpListener::bind((options.host.as_str(), options.port))
        .await
        .with_context(|| format!("listening on {}:{}", options.host, options.port))?;
    println!("listening on {}:{} (WebSocket)", options.host, options.port);

    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, address) = accepted?;
                spawn_connection(stream, address, galaxy.clone(), news.clone());
            }
            _ = tokio::signal::ctrl_c() => {
                galaxy.lock().await.save()?;
                println!("saved, stopping");
                return Ok(());
            }
        }
    }
}

fn spawn_connection(
    stream: TcpStream,
    address: SocketAddr,
    galaxy: Arc<Mutex<Galaxy>>,
    news: broadcast::Sender<News>,
) {
    tokio::spawn(async move {
        if let Err(error) = serve(stream, address, galaxy, news).await {
            println!("{address}: {error:#}");
        }
    });
}

/// A message for everyone connected but the one it comes from (by its presence number).
type News = (u64, ServerMessage);

/// One player's connection: a WebSocket, whatever path it was asked on (Apache forwards `/ws`).
async fn serve(
    stream: TcpStream,
    address: SocketAddr,
    galaxy: Arc<Mutex<Galaxy>>,
    news: broadcast::Sender<News>,
) -> Result<()> {
    stream.set_nodelay(true)?;
    let socket = tokio::time::timeout(
        Duration::from_secs(10),
        tokio_tungstenite::accept_async(stream),
    )
    .await
    .context("no WebSocket handshake in time")?
    .context("not a WebSocket")?;
    let (mut write, mut read) = socket.split();

    // The first text frame says who is there.
    let hello = loop {
        let frame = tokio::time::timeout(Duration::from_secs(10), read.next())
            .await
            .context("no hello in time")?
            .context("closed before hello")??;
        if let Message::Text(text) = frame {
            break text;
        }
    };
    let name = match decode::<ClientMessage>(&hello)? {
        ClientMessage::Hello { protocol, name } => {
            let refusal = if protocol != PROTOCOL_VERSION {
                Some(format!(
                    "this galaxy speaks protocol {PROTOCOL_VERSION}, the game speaks {protocol}: update the game"
                ))
            } else if !is_valid_name(&name) {
                Some("names are 3 to 24 letters, digits, - or _".to_string())
            } else {
                None
            };
            if let Some(reason) = refusal {
                write
                    .send(Message::text(encode(&ServerMessage::Rejected { reason })))
                    .await?;
                return Ok(());
            }
            name
        }
        other => anyhow::bail!("expected hello, got {other:?}"),
    };

    // Coming aboard, under the galaxy's lock: what is heard from now on is what happens after
    // the welcome and the list of who is there, so nothing is missed or told twice.
    let (mut heard, presence, welcome, others) = {
        let mut galaxy = galaxy.lock().await;
        let heard = news.subscribe();
        let welcome = galaxy.arrive(&name);
        let (presence, others) = galaxy.come_aboard(&name);
        news.send((
            presence,
            ServerMessage::Joined {
                presence,
                name: name.clone(),
                place: welcome.place,
            },
        ))
        .ok();
        (heard, presence, welcome, others)
    };
    println!(
        "{address}: {name} comes aboard {}{}",
        mmo_protocol::sol::STATION_NAME,
        if welcome.place.is_none() {
            ", first arrival"
        } else {
            ""
        }
    );
    let result = aboard(
        &mut write, &mut read, &mut heard, welcome, others, presence, &name, address, &galaxy,
        &news,
    )
    .await;
    // However the connection ended, the others see them go.
    {
        let mut galaxy = galaxy.lock().await;
        galaxy.leave(presence);
        news.send((presence, ServerMessage::Left { presence })).ok();
    }
    println!("{address}: {name} disconnected");
    result
}

/// The connection once aboard: what the player says, and what others do, passed on.
#[allow(clippy::too_many_arguments)]
async fn aboard(
    write: &mut (impl SinkExt<Message, Error = tokio_tungstenite::tungstenite::Error> + Unpin),
    read: &mut (impl StreamExt<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin),
    heard: &mut broadcast::Receiver<News>,
    welcome: Welcome,
    others: Vec<ServerMessage>,
    presence: u64,
    name: &str,
    address: SocketAddr,
    galaxy: &Mutex<Galaxy>,
    news: &broadcast::Sender<News>,
) -> Result<()> {
    write
        .send(Message::text(encode(&ServerMessage::Welcome(Box::new(
            welcome,
        )))))
        .await?;
    for message in others {
        write.send(Message::text(encode(&message))).await?;
    }

    loop {
        let frame = tokio::select! {
            frame = read.next() => frame,
            message = heard.recv() => {
                match message {
                    Ok((from, message)) if from != presence => {
                        write.send(Message::text(encode(&message))).await?;
                    }
                    Ok(_) | Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
                continue;
            }
        };
        let Some(frame) = frame else {
            break;
        };
        let text = match frame {
            Ok(Message::Text(text)) => text,
            Ok(Message::Close(_)) | Err(_) => break,
            Ok(_) => continue,
        };
        match decode::<ClientMessage>(&text) {
            Ok(ClientMessage::Moved { place }) => {
                let mut galaxy = galaxy.lock().await;
                if galaxy.moved(presence, name, place) {
                    news.send((presence, ServerMessage::Walked { presence, place }))
                        .ok();
                }
            }
            Ok(ClientMessage::QuestDone { quest }) => {
                println!("{address}: {name} completed quest {quest}");
                galaxy.lock().await.quest_done(name, &quest);
            }
            Ok(ClientMessage::Edit { edit }) => {
                if galaxy.lock().await.edit(edit) {
                    news.send((presence, ServerMessage::Edited { edit })).ok();
                }
            }
            Ok(ClientMessage::Hello { .. }) => {}
            Err(error) => println!("{address}: unreadable message: {error}"),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use mmo_protocol::Place;

    type Client = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<TcpStream>>;

    async fn connect(port: u16, name: &str) -> Client {
        let (mut socket, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws"))
            .await
            .unwrap();
        let hello = ClientMessage::Hello {
            protocol: PROTOCOL_VERSION,
            name: name.into(),
        };
        socket.send(Message::text(encode(&hello))).await.unwrap();
        socket
    }

    async fn next(socket: &mut Client) -> ServerMessage {
        loop {
            let frame = tokio::time::timeout(Duration::from_secs(5), socket.next())
                .await
                .expect("a message in time")
                .unwrap()
                .unwrap();
            if let Message::Text(text) = frame {
                return decode(&text).unwrap();
            }
        }
    }

    #[tokio::test]
    async fn players_see_each_other_come_walk_and_go() {
        let dir = std::env::temp_dir().join(format!("mmo-presence-{}", std::process::id()));
        let galaxy = Arc::new(Mutex::new(Galaxy::load_or_create(&dir, "test", 1).unwrap()));
        let (news, _) = broadcast::channel::<News>(64);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (g, n) = (galaxy.clone(), news.clone());
        tokio::spawn(async move {
            loop {
                let (stream, address) = listener.accept().await.unwrap();
                spawn_connection(stream, address, g.clone(), n.clone());
            }
        });

        let mut alpha = connect(port, "Alpha").await;
        assert!(matches!(next(&mut alpha).await, ServerMessage::Welcome(_)));
        let place = Place {
            position: [2.0, 0.0, -10.0],
            heading: 1.0,
        };
        alpha
            .send(Message::text(encode(&ClientMessage::Moved { place })))
            .await
            .unwrap();
        // Alpha's move is taken before Beta comes (the server reads in order; give it a moment).
        tokio::time::sleep(Duration::from_millis(100)).await;

        let mut beta = connect(port, "Beta").await;
        assert!(matches!(next(&mut beta).await, ServerMessage::Welcome(_)));
        let alpha_presence = match next(&mut beta).await {
            ServerMessage::Joined {
                presence,
                name,
                place: Some(p),
            } if name == "Alpha" && p == place => presence,
            other => panic!("expected Alpha where they stood, got {other:?}"),
        };
        let beta_presence = match next(&mut alpha).await {
            ServerMessage::Joined {
                presence,
                name,
                place: None,
            } if name == "Beta" => presence,
            other => panic!("expected Beta arriving, got {other:?}"),
        };

        let moved = Place {
            position: [3.0, 0.0, -11.0],
            heading: 2.0,
        };
        beta.send(Message::text(encode(&ClientMessage::Moved {
            place: moved,
        })))
        .await
        .unwrap();
        assert_eq!(
            next(&mut alpha).await,
            ServerMessage::Walked {
                presence: beta_presence,
                place: moved
            }
        );

        alpha.close(None).await.unwrap();
        assert_eq!(
            next(&mut beta).await,
            ServerMessage::Left {
                presence: alpha_presence
            }
        );
        std::fs::remove_dir_all(&dir).ok();
    }
}

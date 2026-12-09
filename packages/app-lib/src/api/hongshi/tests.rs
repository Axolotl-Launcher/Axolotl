// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use super::multiplayer::SESSION_TEST;
use super::*;
use tokio::{io::AsyncReadExt, net::TcpListener};

#[tokio::test]
async fn kernel_close_requires_an_explicit_command() {
    for input in [b"".as_slice(), b"ignored\n", b"\xff\n"] {
        let close = wait_kernel_close(input);
        tokio::pin!(close);
        assert!(futures::poll!(&mut close).is_pending());
    }
    tokio::time::timeout(
        Duration::from_secs(1),
        wait_kernel_close(b"ignored\n close \n".as_slice()),
    )
    .await
    .expect("an explicit close command must stop the kernel");
}

fn binary_name() -> &'static str {
    if cfg!(windows) {
        "kernel-fixture.exe"
    } else {
        "kernel-fixture"
    }
}

fn fixture() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/api/hongshi/kernel-fixture.rs");
    assert!(
        std::process::Command::new("rustc")
            .arg("--edition=2024")
            .arg(source)
            .arg("-o")
            .arg(directory.path().join(binary_name()))
            .status()
            .unwrap()
            .success()
    );
    directory
}

fn test_node(address: &str) -> HongshiNode {
    HongshiNode {
        name: address.into(),
        address: address.into(),
        latency_ms: Some(1),
        reachable: true,
        cached: false,
    }
}

#[tokio::test]
async fn node_attempts_fallback_only_in_automatic_mode_and_exit_zero_closes() {
    let _serial = SESSION_TEST.lock().await;
    let fixture = fixture();
    let binary = fixture.path().join(binary_name());
    for (first, manual, expected) in [
        ("error.example.com", false, "closed"),
        ("timeout.example.com", false, "closed"),
        ("error.example.com", true, "error"),
        ("abnormal.example.com", false, "error"),
        ("empty-close.example.com", false, "early-close"),
        ("immediate.example.com", false, "immediate-close"),
    ] {
        let (id, token, done) = reserve_session(25565, None).await.unwrap();
        let (sender, receiver) = oneshot::channel();
        let mut ready = Some(sender);
        let result = host_kernels(
            id,
            25565,
            manual.then(|| first.into()),
            &binary,
            vec![test_node(first), test_node("closed.example.com")],
            &token,
            &mut ready,
            CONTROL_PORT,
        )
        .await;
        let snapshot = HONGSHI_STATE.lock().await.clone();
        match expected {
            "closed" => {
                assert!(result.is_ok());
                assert_eq!(snapshot.node.unwrap().name, "closed.example.com");
                assert_eq!(snapshot.status, HongshiStatus::Closed);
                assert!(receiver.await.unwrap().is_ok());
            }
            "early-close" => {
                assert!(result.is_ok());
                assert_eq!(snapshot.status, HongshiStatus::Closed);
                assert_eq!(snapshot.last_exit_code, Some(0));
                assert!(receiver.await.unwrap().is_err());
            }
            "immediate-close" => {
                assert!(result.is_ok());
                assert_eq!(snapshot.status, HongshiStatus::Closed);
                assert_eq!(snapshot.last_exit_code, Some(0));
                let _ = receiver.await.unwrap();
            }
            "error" => {
                assert!(result.is_err());
                assert_eq!(snapshot.node.unwrap().name, first);
                assert_eq!(
                    snapshot.last_exit_code,
                    Some(if manual { 2 } else { 3 })
                );
            }
            _ => unreachable!(),
        }
        assert!(HONGSHI_STATE.lock().await.public_address.is_none());
        finish_session(id, &token, result, &mut ready, done).await;
        assert!(HONGSHI_RUNTIME.lock().await.session.is_none());
    }
}

#[tokio::test]
async fn a_second_endpoint_cannot_replace_the_first_address() {
    let _serial = SESSION_TEST.lock().await;
    let fixture = fixture();
    let (id, token, done) = reserve_session(25565, None).await.unwrap();
    let mut kernel = spawn_kernel(
        &fixture.path().join(binary_name()),
        &test_node("double.example.com"),
        25565,
        id,
        CONTROL_PORT,
    )
    .await
    .unwrap();
    let cancellation = token.clone();
    let (sender, receiver) = oneshot::channel();
    let actor = tokio::spawn(async move {
        let mut ready = Some(sender);
        assert!(matches!(
            supervise_kernel(
                &mut kernel,
                id,
                &cancellation,
                &mut ready,
                START_TIMEOUT
            )
            .await
            .unwrap(),
            Attempt::Cancelled
        ));
        finish_kernel(&mut kernel).await;
        assert!(kernel.child.try_wait().unwrap().is_some());
        assert!(kernel.readers.iter().all(|reader| reader.is_finished()));
        finish_session(
            id,
            &cancellation,
            Err(eyre::eyre!("cancelled")),
            &mut ready,
            done,
        )
        .await;
    });
    receiver.await.unwrap().unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(
        HONGSHI_STATE.lock().await.public_address.as_deref(),
        Some("relay.example.com:34575")
    );
    stop().await.unwrap();
    actor.await.unwrap();
    assert!(HONGSHI_STATE.lock().await.public_address.is_none());
}

#[tokio::test]
async fn real_child_output_timeout_exit_and_cancellation_are_supervised() {
    let _serial = SESSION_TEST.lock().await;
    let fixture = fixture();
    let binary = fixture.path().join(binary_name());
    for (address, expected) in [
        ("closed.example.com", "closed"),
        ("immediate.example.com", "immediate"),
        ("error.example.com", "error"),
        ("invalid.example.com", "output"),
        ("timeout.example.com", "timeout"),
        ("noisy.example.com", "cancel"),
    ] {
        let (id, token, done) = reserve_session(25565, None).await.unwrap();
        let mut kernel =
            spawn_kernel(&binary, &test_node(address), 25565, id, CONTROL_PORT)
                .await
                .unwrap();
        let (sender, receiver) = oneshot::channel::<eyre::Result<()>>();
        let mut ready = Some(sender);
        if expected == "cancel" {
            let cancel = token.clone();
            tokio::spawn(async move {
                receiver.await.unwrap().unwrap();
                cancel.cancel();
            });
        }
        let attempt = supervise_kernel(
            &mut kernel,
            id,
            &token,
            &mut ready,
            if expected == "timeout" {
                Duration::from_millis(20)
            } else {
                Duration::from_secs(5)
            },
        )
        .await
        .unwrap();
        match expected {
            "closed" => assert!(matches!(attempt, Attempt::Exited(0, true))),
            "immediate" => assert!(matches!(attempt, Attempt::Exited(0, _))),
            "error" => assert!(matches!(attempt, Attempt::Exited(2, false))),
            "output" => assert!(matches!(attempt, Attempt::OutputError(_))),
            "timeout" => assert!(matches!(attempt, Attempt::TimedOut)),
            "cancel" => assert!(matches!(attempt, Attempt::Cancelled)),
            _ => unreachable!(),
        }
        finish_kernel(&mut kernel).await;
        assert!(kernel.child.try_wait().unwrap().is_some());
        assert!(kernel.readers.iter().all(|reader| reader.is_finished()));
        finish_session(id, &token, Ok(()), &mut ready, done).await;
    }
}

#[tokio::test]
async fn switching_provider_cancels_and_reaps_pending_kernel_before_restart() {
    let _serial = SESSION_TEST.lock().await;
    let fixture = fixture();
    let binary = fixture.path().join(binary_name());
    let (id, token, done) = reserve_session(25565, None).await.unwrap();
    let mut kernel = spawn_kernel(
        &binary,
        &test_node("timeout.example.com"),
        25565,
        id,
        CONTROL_PORT,
    )
    .await
    .unwrap();
    let actor_token = token.clone();
    let actor = tokio::spawn(async move {
        let mut ready = None;
        assert!(matches!(
            supervise_kernel(
                &mut kernel,
                id,
                &actor_token,
                &mut ready,
                START_TIMEOUT
            )
            .await
            .unwrap(),
            Attempt::Cancelled
        ));
        finish_kernel(&mut kernel).await;
        assert!(kernel.child.try_wait().unwrap().is_some());
        assert!(kernel.readers.iter().all(|reader| reader.is_finished()));
        finish_session(
            id,
            &actor_token,
            Err(eyre::eyre!("RedStone operation cancelled")),
            &mut ready,
            done,
        )
        .await;
    });
    tokio::time::timeout(
        Duration::from_secs(5),
        multiplayer::switch_provider(MultiplayerProvider::Terracotta),
    )
    .await
    .unwrap()
    .unwrap();
    actor.await.unwrap();
    assert!(token.is_cancelled());
    assert!(HONGSHI_RUNTIME.lock().await.session.is_none());
    assert!(HONGSHI_STATE.lock().await.public_address.is_none());
    let (next, token, done) = reserve_session(25566, None).await.unwrap();
    assert!(next > id);
    update_state(id, |state| {
        state.public_address = Some("stale.example.com:12345".into())
    })
    .await;
    assert!(HONGSHI_STATE.lock().await.public_address.is_none());
    token.cancel();
    finish_session(
        next,
        &token,
        Err(eyre::eyre!("cancelled")),
        &mut None,
        done,
    )
    .await;
}

#[tokio::test]
async fn truncated_node_response_falls_back_to_validated_v21_disk_cache() {
    let directory = TestDirectory::new();
    let path = directory.0.join("nodes.json");
    std::fs::write(&path, br#"{"cached region":"relay.example.com"}"#).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = [0; 2048];
        let _bytes_read = stream.read(&mut request).await.unwrap();
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{").await.unwrap();
    });
    let (map, cached) = load_node_map_from(
        &crate::util::http::client_builder().build().unwrap(),
        &url,
        &path,
        &Mutex::new(NodeCache::default()),
        true,
    )
    .await
    .unwrap();
    assert!(cached);
    assert_eq!(map["cached region"], "relay.example.com");
    server.await.unwrap();
}

#[tokio::test]
async fn node_fallback_ignores_legacy_and_invalid_v21_cache_files() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("nodes.json"),
        br#"{"legacy":"old.example.com"}"#,
    )
    .unwrap();
    let path = directory.path().join("v2.1/nodes.json");
    let (url, server) = http_server(vec![
        (503, String::new(), Vec::new()),
        (503, String::new(), Vec::new()),
        (503, String::new(), Vec::new()),
    ])
    .await;
    let client = crate::util::http::client_builder().build().unwrap();
    let cache = Mutex::new(NodeCache::default());
    assert!(
        load_node_map_from(&client, &url, &path, &cache, true)
            .await
            .is_err()
    );
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, br#"{"invalid":"127.0.0.1"}"#).unwrap();
    assert!(
        load_node_map_from(&client, &url, &path, &cache, true)
            .await
            .is_err()
    );
    std::fs::write(&path, br#"{"v21":"new.example.com"}"#).unwrap();
    let (map, cached) = load_node_map_from(&client, &url, &path, &cache, true)
        .await
        .unwrap();
    assert!(cached);
    assert_eq!(map.len(), 1);
    assert_eq!(map["v21"], "new.example.com");
    assert_eq!(server.await.unwrap().len(), 3);
}

#[tokio::test]
async fn bound_game_port_changes_require_restart_and_game_exit_reaps_the_kernel()
 {
    let _serial = SESSION_TEST.lock().await;
    let fixture = fixture();
    observe_minecraft_log(
        "bound-game",
        "Game",
        "process",
        "Local game hosted on port 25565",
    )
    .await;
    let (id, token, done) = reserve_session(25565, Some("bound-game".into()))
        .await
        .unwrap();
    let mut kernel = spawn_kernel(
        &fixture.path().join(binary_name()),
        &test_node("double.example.com"),
        25565,
        id,
        CONTROL_PORT,
    )
    .await
    .unwrap();
    let cancellation = token.clone();
    let (sender, receiver) = oneshot::channel();
    let actor = tokio::spawn(async move {
        let mut ready = Some(sender);
        assert!(matches!(
            supervise_kernel(
                &mut kernel,
                id,
                &cancellation,
                &mut ready,
                START_TIMEOUT
            )
            .await
            .unwrap(),
            Attempt::Cancelled
        ));
        finish_kernel(&mut kernel).await;
        assert!(kernel.child.try_wait().unwrap().is_some());
        assert!(kernel.readers.iter().all(|reader| reader.is_finished()));
        finish_session(
            id,
            &cancellation,
            Err(eyre::eyre!("cancelled")),
            &mut ready,
            done,
        )
        .await;
    });
    receiver.await.unwrap().unwrap();
    observe_minecraft_log(
        "bound-game",
        "Game",
        "process",
        "Local game hosted on port 25566",
    )
    .await;
    assert!(HONGSHI_STATE.lock().await.port_changed);
    assert_eq!(HONGSHI_STATE.lock().await.local_port, Some(25565));
    minecraft_process_finished("bound-game").await;
    actor.await.unwrap();
    assert!(HONGSHI_RUNTIME.lock().await.session.is_none());
    assert!(HONGSHI_STATE.lock().await.public_address.is_none());
    assert!(!HONGSHI_STATE.lock().await.port_changed);
    assert!(
        get_detected_ports()
            .await
            .iter()
            .all(|port| port.instance_id != "bound-game")
    );
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir()
            .join(format!("axolotl-hongshi-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

async fn http_server(
    responses: Vec<(u16, String, Vec<u8>)>,
) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, headers, body) in responses {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = Vec::new();
            loop {
                let mut buffer = [0; 1024];
                let read = stream.read(&mut buffer).await.unwrap();
                request.extend_from_slice(&buffer[..read]);
                if read == 0
                    || request.windows(4).any(|bytes| bytes == b"\r\n\r\n")
                {
                    break;
                }
            }
            requests.push(String::from_utf8_lossy(&request).to_string());
            stream.write_all(format!("HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nConnection: close\r\n{headers}\r\n", body.len()).as_bytes()).await.unwrap();
            stream.write_all(&body).await.unwrap();
        }
        requests
    });
    (url, task)
}

#[test]
fn node_names_are_dynamic_and_empty_maps_are_valid() {
    let map =
        parse_node_map(br#"{"region renamed":"relay.example.com"}"#).unwrap();
    assert_eq!(map["region renamed"], "relay.example.com");
    assert!(parse_node_map(b"{}").unwrap().is_empty());
    for bad in [
        br#"{"bad":"127.0.0.1"}"#.as_slice(),
        br#"{"bad":"https://relay.example.com"}"#,
        b"[]",
        br#"{"":"relay.example.com"}"#,
    ] {
        assert!(parse_node_map(bad).is_err());
    }
}

#[tokio::test]
async fn node_cache_refresh_empty_and_cooldown() {
    let directory = TestDirectory::new();
    let path = directory.0.join("nodes.json");
    let cache = Mutex::new(NodeCache::default());
    let (url, server) = http_server(vec![
        (
            200,
            String::new(),
            br#"{"first":"relay.example.com"}"#.to_vec(),
        ),
        (200, String::new(), b"{}".to_vec()),
        (429, "Retry-After: 61\r\n".into(), b"{}".to_vec()),
    ])
    .await;
    let client = crate::util::http::client_builder().build().unwrap();
    assert_eq!(
        load_node_map_from(&client, &url, &path, &cache, false)
            .await
            .unwrap()
            .0
            .len(),
        1
    );
    assert_eq!(
        load_node_map_from(&client, &url, &path, &cache, false)
            .await
            .unwrap()
            .0
            .len(),
        1
    );
    assert!(
        load_node_map_from(&client, &url, &path, &cache, true)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    assert!(
        parse_node_map(&std::fs::read(&path).unwrap())
            .unwrap()
            .is_empty()
    );
    assert!(
        load_node_map_from(&client, &url, &path, &cache, true)
            .await
            .unwrap()
            .1
    );
    assert!(
        load_node_map_from(&client, &url, &path, &cache, true)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    assert_eq!(server.await.unwrap().len(), 3);
}

#[tokio::test]
async fn output_reader_handles_chunks_and_rejects_oversized_lines() {
    let directory = TestDirectory::new();
    let log = Arc::new(Mutex::new(
        tokio::fs::File::create(directory.0.join("output.log"))
            .await
            .unwrap(),
    ));
    let (mut writer, reader) = tokio::io::duplex(128);
    let (sender, mut receiver) = mpsc::channel(16);
    let task = tokio::spawn(read_output(reader, true, log, sender, false));
    writer.write_all(b"unrelated\n{\"end").await.unwrap();
    writer
        .write_all(b"point\":\"relay.example.com:34575\"}\n")
        .await
        .unwrap();
    assert!(
        matches!(receiver.recv().await, Some(OutputEvent::Endpoint(address)) if address == "relay.example.com:34575")
    );
    let send = tokio::spawn(async move {
        let _ = writer.write_all(&vec![b'a'; MAX_OUTPUT_LINE + 1]).await;
    });
    assert!(matches!(receiver.recv().await, Some(OutputEvent::Error(_))));
    task.await.unwrap();
    send.await.unwrap();
}

#[tokio::test]
async fn stale_sessions_cannot_update_or_release_current_provider() {
    let _serial = SESSION_TEST.lock().await;
    let (id, token, done) = reserve_session(25565, None).await.unwrap();
    assert!(reserve_session(25565, None).await.is_err());
    update_state(id - 1, |state| state.public_address = Some("stale".into()))
        .await;
    assert!(HONGSHI_STATE.lock().await.public_address.is_none());
    let (old_done, _) = watch::channel(false);
    finish_session(
        id - 1,
        &CancellationToken::new(),
        Ok(()),
        &mut None,
        old_done,
    )
    .await;
    assert_eq!(
        HONGSHI_RUNTIME.lock().await.session.as_ref().unwrap().id,
        id
    );
    assert_eq!(
        multiplayer::get_state().await.active_provider,
        Some(MultiplayerProvider::Hongshi)
    );
    let stop = tokio::spawn(stop());
    token.cancelled().await;
    finish_session(id, &token, Err(eyre::eyre!("cancelled")), &mut None, done)
        .await;
    stop.await.unwrap().unwrap();
    assert_eq!(HONGSHI_STATE.lock().await.status, HongshiStatus::Idle);
    assert!(HONGSHI_RUNTIME.lock().await.session.is_none());
}

#[tokio::test]
async fn game_exit_cancels_bound_session_during_startup() {
    let _serial = SESSION_TEST.lock().await;
    observe_minecraft_log(
        "redstone-test",
        "Test",
        "process",
        "Local game hosted on port 54321",
    )
    .await;
    assert!(
        get_detected_ports()
            .await
            .iter()
            .any(|port| port.instance_id == "redstone-test"
                && port.port == 54321)
    );
    let (id, token, done) =
        reserve_session(54321, Some("redstone-test".into()))
            .await
            .unwrap();
    update_state(id, |state| state.status = HongshiStatus::Starting).await;
    let exit = tokio::spawn(minecraft_process_finished("redstone-test"));
    token.cancelled().await;
    finish_session(id, &token, Err(eyre::eyre!("cancelled")), &mut None, done)
        .await;
    exit.await.unwrap();
    assert!(
        get_detected_ports()
            .await
            .iter()
            .all(|port| port.instance_id != "redstone-test")
    );
}

#[test]
fn parses_hongshi21_json_and_custom_relay_addresses() {
    assert_eq!(
        parse_endpoint(r#"{"endpoint":"relay.example.com:34575"}"#, false)
            .unwrap()
            .as_deref(),
        Some("relay.example.com:34575")
    );
    assert!(parse_endpoint(r#"{"endpoint":0}"#, false).is_err());
    assert!(
        parse_endpoint(r#"{"endpoint":"127.0.0.1:34575"}"#, false).is_err()
    );
    assert_eq!(
        parse_endpoint("endpoint=relay.example.com:34575", false).unwrap(),
        None
    );
    assert_eq!(
        parse_custom_relay("relay.example.com").unwrap(),
        ("relay.example.com".into(), 9768)
    );
    assert_eq!(
        parse_custom_relay("127.0.0.1:7835").unwrap(),
        ("127.0.0.1".into(), 7835)
    );
    assert!(parse_custom_relay("relay.example.com:0").is_err());
    assert!(
        parse_node_map(br#"{"migration":"help.hongshi.site"}"#)
            .unwrap()
            .is_empty()
    );
}

#[test]
#[ignore = "subprocess worker for the embedded kernel integration test"]
fn embedded_kernel_child() {
    let Some(control) = std::env::var_os("AXOLOTL_HONGSHI_TEST_CONTROL_PORT")
    else {
        return;
    };
    let game = std::env::var_os("AXOLOTL_HONGSHI_TEST_GAME_PORT").unwrap();
    println!();
    std::process::exit(run_embedded_kernel(&[
        "127.0.0.1".into(),
        control,
        game,
    ]));
}

#[tokio::test]
async fn embedded_kernel_forwards_to_minecraft_and_releases_the_room() {
    use tokio::io::AsyncBufReadExt;
    let relay_host = std::net::Ipv4Addr::LOCALHOST;
    let available_port = || {
        std::net::TcpListener::bind((relay_host, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    };
    let control_port = available_port();
    let tunnel_port = loop {
        let port = available_port();
        if port != control_port {
            break port;
        }
    };
    let mut relay = hongshi_core21::server::Server::new(
        tunnel_port..=tunnel_port,
        control_port,
    );
    relay.set_bind_addr(relay_host.into());
    relay.set_bind_tunnels(relay_host.into());
    let worker =
        tokio_util::task::AbortOnDropHandle::new(tokio::spawn(relay.listen()));
    let game = TcpListener::bind((relay_host, 0)).await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), async {
        while TcpStream::connect((relay_host, control_port))
            .await
            .is_err()
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    let mut child = hidden_command(&std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "api::hongshi::tests::embedded_kernel_child",
            "--nocapture",
        ])
        .env(
            "AXOLOTL_HONGSHI_TEST_CONTROL_PORT",
            control_port.to_string(),
        )
        .env(
            "AXOLOTL_HONGSHI_TEST_GAME_PORT",
            game.local_addr().unwrap().port().to_string(),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    tokio::time::timeout(Duration::from_secs(12), async {
        let mut lines =
            tokio::io::BufReader::new(child.stdout.take().unwrap()).lines();
        loop {
            let line = lines
                .next_line()
                .await
                .unwrap()
                .expect("embedded client exited early");
            if parse_endpoint(&line, true).unwrap().is_some() {
                break;
            }
        }
        let mut player =
            TcpStream::connect((relay_host, tunnel_port)).await.unwrap();
        player.write_all(b"hello").await.unwrap();
        let (mut game, _) = game.accept().await.unwrap();
        let mut bytes = [0; 5];
        game.read_exact(&mut bytes).await.unwrap();
        assert_eq!(&bytes, b"hello");
        game.write_all(b"world").await.unwrap();
        player.read_exact(&mut bytes).await.unwrap();
        assert_eq!(&bytes, b"world");
        child
            .stdin
            .take()
            .unwrap()
            .write_all(b"close\n")
            .await
            .unwrap();
        assert!(child.wait().await.unwrap().success());
        assert_eq!(player.read(&mut bytes).await.unwrap(), 0);
    })
    .await
    .unwrap();
    drop(worker);
}

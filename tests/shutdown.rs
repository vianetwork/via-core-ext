#![cfg(unix)]

use std::{process::Stdio, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    process::Command,
    time::timeout,
};

#[tokio::test]
async fn sigterm_exits_cleanly() {
    let mut proxy = Command::new(env!("CARGO_BIN_EXE_via-core-ext"))
        .env_clear()
        .env("VIA_DA_CLIENT_DA_BACKEND", "inmemory")
        .env("PORT", "0")
        .env("METRICS_PORT", "0")
        .env("RUST_LOG", "info")
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .unwrap();

    timeout(Duration::from_secs(8), async {
        let mut lines = BufReader::new(proxy.stdout.take().unwrap()).lines();
        while let Some(line) = lines.next_line().await.unwrap() {
            if line.contains("Server listening") {
                let status = Command::new("kill")
                    .arg("-TERM")
                    .arg(proxy.id().unwrap().to_string())
                    .status()
                    .await
                    .unwrap();
                assert!(status.success());
                let exit = proxy.wait().await.unwrap();
                assert!(exit.success(), "proxy exited with {exit}");
                return;
            }
        }
        panic!("proxy exited before listening");
    })
    .await
    .expect("proxy did not start and stop within the container grace period");
}

// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

use std::io::{self, Write};
use std::time::Duration;

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    let node = args.get(2).map(String::as_str).unwrap_or("normal.example.com");
    if node == "error.example.com" {
        std::process::exit(2);
    }
    if node == "empty-close.example.com" {
        return;
    }
    if node == "abnormal.example.com" {
        std::process::exit(3);
    }
    if node == "timeout.example.com" {
        loop {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    if node == "noisy.example.com" {
        for _ in 0..2000 {
            eprintln!("{}", "stderr stays drained ".repeat(64));
        }
    }
    if node == "invalid.example.com" {
        println!("{}", r#"{"endpoint":"relay.example.com:0"}"#);
    } else {
        println!("{}", r#"{"endpoint":"relay.example.com:34575"}"#);
    }
    io::stdout().flush().unwrap();
    if node == "double.example.com" {
        println!("{}", r#"{"endpoint":"other.example.com:34576"}"#);
        io::stdout().flush().unwrap();
    }
    if node == "immediate.example.com" {
        return;
    }
    if node == "closed.example.com" {
        std::thread::sleep(Duration::from_millis(100));
        return;
    }
    loop {
        std::thread::sleep(Duration::from_secs(1));
    }
}

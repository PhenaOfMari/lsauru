#![allow(non_snake_case)]

use std::collections::HashMap;
use std::process::Command;
use serde::Deserialize;
use version_compare::Cmp;

#[derive(Deserialize)]
struct MultiInfo {
    results: Vec<Info>
}

#[derive(Deserialize)]
struct Info {
    Name: String,
    Version: String
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pacman_output = Command::new("pacman").arg("-Qme").output()?;
    let pacman_results = String::from_utf8(pacman_output.stdout)?;

    let mut rpc_url = String::from("https://aur.archlinux.org/rpc/v5/info?");
    let packages: Vec<_> = pacman_results.lines()
        .filter(|line| !line.contains("-debug"))
        .map(|line| {
            let mut tokens = line.split_whitespace();
            let name = tokens.next().unwrap();
            let version = tokens.next().unwrap();
            rpc_url += &format!("arg[]={name}&");
            (name, version)
        })
        .collect();

    let curl_output = Command::new("curl")
        .args(["-X", "GET", &rpc_url, "-H", "accept: application/json"])
        .output()?;
    let multi_info: MultiInfo = serde_json::from_slice(&curl_output.stdout)?;
    let query_results: HashMap<_, _> = multi_info.results.into_iter()
        .map(|info| (info.Name, info.Version))
        .collect();

    let mut no_reports = true;
    for (name, version) in packages {
        if let Some(aur_version) = query_results.get(name) {
            if version_compare::compare(version, aur_version) == Ok(Cmp::Lt) {
                println!("{name} {version} -> {aur_version}");
                no_reports = false;
            }
        } else {
            println!("{name} {version} -> Not Found");
            no_reports = false;
        }
    }
    if no_reports {
        println!("All packages up to date.");
    }

    Ok(())
}

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};

use clap::Parser;

const TARGET_SINK: &str = "sink_soundboard";

fn exec(id: u8, volume: f64) -> Result<(), Box<dyn std::error::Error>> {
    let home = env::var("HOME")?;
    let sound_path = PathBuf::from(home)
        .join(".local/share/soundwave")
        .join(format!("sound-{id}.mp3"));
    let status = Command::new("pw-play")
        .arg("--target")
        .arg(TARGET_SINK)
        .arg("--volume")
        .arg(format!("{volume}"))
        .arg(sound_path)
        .status()?;
    if !status.success() {
        Err("Unable to execute command".to_string().into())
    } else {
        eprintln!("Success! Playing sound-{id}.mp3");
        Ok(())
    }
}

#[derive(Debug)]
pub struct Config {
    pub entries: HashMap<u8, f64>,
}

impl Config {
    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let config_path = dirs::config_dir()
            .map(|p| p.join("soundwave.toml"))
            .ok_or("Unable to find config file")?;

        Self::load_from_path(config_path)
    }

    pub fn load_from_path(path: PathBuf) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(&path)
            .map_err(|e| format!("Read error from {}: {e}", path.display()))?;
        let raw: HashMap<String, f64> = toml::from_str(&content)?;

        let mut entries = HashMap::new();
        for (k, val) in raw {
            let key: u8 = k
                .parse()
                .map_err(|_| format!("Invalid key: {k:?}. Must be a number 1..9"))?;
            if !(1..=9).contains(&key) {
                return Err(format!("Invalid key: {key}. Only 1..9 allowed").into());
            }
            if !(0.0..=1.0).contains(&val) {
                return Err(format!("Invalid value for key {key}: {val}. Only 0 -> 1 allowed").into());
            }
            entries.insert(key, val);
        }

        Ok(Config { entries })
    }

    pub fn get_value(&self, key: u8) -> Option<f64> {
        self.entries.get(&key).copied()
    }
}

fn config_value(key: u8, verbose: bool) -> f64 {
    match Config::load() {
        Ok(config) => {
            config.get_value(key).unwrap_or_else(|| 1f64)
        }
        Err(e) => {
            if verbose {
                eprintln!("[Soundwave] {e}");
            }
            1.0
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    name="soundwave",
    about="fast and simple soundboards! (and in Rust btw)",
    version="1.0.0"
)]
struct Cli {
    #[arg(value_parser = clap::value_parser!(u8).range(1..=9))]
    id: u8,

    #[arg(short, long)]
    verbose: bool
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = exec(cli.id, config_value(cli.id, cli.verbose)) {
        if cli.verbose {
            eprintln!("[Soundwave] {e}")
        }
    }
}

mod sleep;
mod tui;

use chrono::TimeDelta;
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, default_value_t = 15)]
    sleep_delay: u64,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Calculate wake times if sleeping now
    Now,
    /// Calculate bedtimes for a wake time (HH:MM)
    Wake { at: String },
    /// Launch interactive terminal UI
    Tui,
}

fn main() {
    let args = Args::parse();

    match args.command {
        Some(Command::Now) => print_now(args.sleep_delay),
        Some(Command::Wake { at }) => print_wake(at, args.sleep_delay),
        Some(Command::Tui) | None => {
            if let Err(err) = tui::run(args.sleep_delay) {
                eprintln!("Error: {err}");
            }
        }
    }
}

fn print_now(sleep_delay: u64) {
    let now = chrono::Local::now();
    let fall_asleep_at = now + TimeDelta::minutes(sleep_delay as i64);

    let times = sleep::calculate_wake_times(fall_asleep_at);
    sleep::print_wake_times(now, fall_asleep_at, &times);
}

fn print_wake(at: String, sleep_delay: u64) {
    let wake = sleep::parse_wake_time(&at);
    let sleep_start = wake - TimeDelta::minutes(sleep_delay as i64);

    let times = sleep::calculate_bedtimes(sleep_start, wake);
    sleep::print_bedtimes(&at, &times);
}

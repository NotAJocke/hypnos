mod sleep;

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
    Now,
    Wake { at: String },
}

fn main() {
    let args = Args::parse();

    match args.command {
        Some(Command::Now) => {
            let now = chrono::Local::now();
            let fall_asleep_at = now + TimeDelta::minutes(args.sleep_delay as i64);

            let times = sleep::calculate_wake_times(fall_asleep_at);
            sleep::print_wake_times(now, fall_asleep_at, &times);
        }
        Some(Command::Wake { at }) => {
            let wake = sleep::parse_wake_time(&at);
            let sleep_start = wake - TimeDelta::minutes(args.sleep_delay as i64);

            let times = sleep::calculate_bedtimes(sleep_start, wake);
            sleep::print_bedtimes(&at, &times);
        }
        None => {}
    }
}

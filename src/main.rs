use chrono::{DateTime, Local, NaiveTime, TimeDelta, TimeZone};
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Args {
    /// Time to fall asleep in minutes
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

const SLEEP_CYCLE: TimeDelta = TimeDelta::minutes(90);

fn main() {
    let args = Args::parse();

    match args.command {
        Some(Command::Now) => {
            println!("🌙 Hypnos — Sleep now\n");

            let current_time = Local::now();
            let time_after_delay = current_time + TimeDelta::minutes(args.sleep_delay as i64);

            println!("Now: {}", current_time.format("%H:%M"));
            println!("Falling asleep at: {}", time_after_delay.format("%H:%M"));

            let cycles = make_cycles(time_after_delay, 4, 6);

            println!("\nWake-up times:");
            for (i, &cycle) in cycles.iter().enumerate() {
                let delta = cycle - time_after_delay;
                println!(
                    "  {} — {}h{:02} of sleep {}",
                    cycle.format("%H:%M"),
                    delta.num_hours(),
                    delta.num_minutes() - delta.num_hours() * 60,
                    if i >= cycles.len() - 2 { "⭐" } else { "" }
                )
            }
        }
        Some(Command::Wake { at }) => {
            println!("🌙 Hypnos — Wake at {}\n", at);

            let now = Local::now();
            let parsed = NaiveTime::parse_from_str(&at, "%H:%M").unwrap();

            let mut date = now.date_naive();
            let mut wake = Local.from_local_datetime(&date.and_time(parsed)).unwrap();

            if wake <= now {
                date = date.succ_opt().unwrap();
                wake = Local.from_local_datetime(&date.and_time(parsed)).unwrap();
            }

            let sleep_start = wake - TimeDelta::minutes(args.sleep_delay as i64);

            println!("Bedtimes:");
            for i in (4..=6).rev() {
                let bedtime = sleep_start - SLEEP_CYCLE * i as i32;
                let delta = wake - bedtime;
                println!(
                    "  {} — {}h{:02} of sleep {}",
                    bedtime.format("%H:%M"),
                    delta.num_hours(),
                    delta.num_minutes() - delta.num_hours() * 60,
                    if i <= 5 { "⭐" } else { "" }
                )
            }
        }
        None => {}
    }
}

fn make_cycles(from: DateTime<Local>, min: usize, max: usize) -> Vec<DateTime<Local>> {
    let mut cycles = Vec::with_capacity(max + 1 - min);

    for i in min..=max {
        cycles.push(from.clone() + SLEEP_CYCLE * i as i32)
    }

    cycles
}

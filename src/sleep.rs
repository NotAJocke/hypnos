use chrono::{DateTime, Local, NaiveTime, TimeDelta, TimeZone};

const SLEEP_CYCLE: TimeDelta = TimeDelta::minutes(90);
const MIN_CYCLES: usize = 4;
const MAX_CYCLES: usize = 6;

#[derive(Debug, Clone)]
pub struct SleepTime {
    pub time: DateTime<Local>,
    pub duration: TimeDelta,
    pub recommended: bool,
}

pub fn parse_wake_time(at: &str) -> DateTime<Local> {
    let now = Local::now();
    let parsed = NaiveTime::parse_from_str(at, "%H:%M").unwrap();

    let mut date = now.date_naive();
    let mut wake = Local.from_local_datetime(&date.and_time(parsed)).unwrap();

    if wake <= now {
        date = date.succ_opt().unwrap();
        wake = Local.from_local_datetime(&date.and_time(parsed)).unwrap();
    }

    wake
}

pub fn calculate_wake_times(fall_asleep_at: DateTime<Local>) -> Vec<SleepTime> {
    (MIN_CYCLES..=MAX_CYCLES)
        .map(|i| {
            let time = fall_asleep_at + SLEEP_CYCLE * i as i32;
            let duration = SLEEP_CYCLE * i as i32;
            SleepTime {
                time,
                duration,
                recommended: i == 5 || i == 6,
            }
        })
        .collect()
}

pub fn calculate_bedtimes(sleep_start: DateTime<Local>, _wake: DateTime<Local>) -> Vec<SleepTime> {
    (MIN_CYCLES..=MAX_CYCLES)
        .rev()
        .map(|i| {
            let time = sleep_start - SLEEP_CYCLE * i as i32;
            let duration = SLEEP_CYCLE * i as i32;
            SleepTime {
                time,
                duration,
                recommended: i == 5 || i == 6,
            }
        })
        .collect()
}

pub fn format_duration(delta: TimeDelta) -> String {
    format!(
        "{}h{:02}",
        delta.num_hours(),
        delta.num_minutes() - delta.num_hours() * 60
    )
}

pub fn print_wake_times(
    current_time: DateTime<Local>,
    fall_asleep_at: DateTime<Local>,
    times: &[SleepTime],
) {
    println!("🌙 Hypnos — Sleep now\n");
    println!("Now: {}", current_time.format("%H:%M"));
    println!("Falling asleep at: {}", fall_asleep_at.format("%H:%M"));

    println!("\nWake-up times:");
    for (i, st) in times.iter().enumerate() {
        println!(
            "  {} — {} of sleep {}",
            st.time.format("%H:%M"),
            format_duration(st.duration),
            if i >= times.len() - 2 { "⭐" } else { "" }
        )
    }
}

pub fn print_bedtimes(wake_at: &str, times: &[SleepTime]) {
    println!("🌙 Hypnos — Wake at {}\n", wake_at);
    println!("Bedtimes:");

    for st in times {
        println!(
            "  {} — {} of sleep {}",
            st.time.format("%H:%M"),
            format_duration(st.duration),
            if st.recommended { "⭐" } else { "" }
        )
    }
}

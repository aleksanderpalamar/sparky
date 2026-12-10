use std::time::Duration;

pub fn clock(left: Duration) -> String {
    let seconds = whole_seconds(left);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub fn short(left: Duration) -> String {
    let seconds = whole_seconds(left);
    match seconds {
        0..60 => format!("{seconds}s"),
        _ => format!("{}m", seconds / 60),
    }
}

fn whole_seconds(left: Duration) -> u64 {
    let extra = u64::from(left.subsec_nanos() > 0);
    left.as_secs() + extra
}

use std::fs::File;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::thread;
use std::time::{Duration, Instant};

pub fn run_with_time_limit(
    program: &Path,
    input: &Path,
    output: &Path,
    time_limit: Duration,
) -> Option<(ExitStatus, Duration)> {
    let mut child = Command::new(program)
        .stdin(File::open(input).unwrap())
        .stdout(File::create(output).unwrap())
        .spawn()
        .unwrap();
    let start = Instant::now();
    loop {
        let status = child.try_wait().unwrap();
        let elapsed = start.elapsed();
        if let Some(status) = status {
            return (elapsed <= time_limit).then_some((status, elapsed));
        }
        if elapsed >= time_limit {
            child.kill().unwrap();
            child.wait().unwrap();
            return None;
        }
        thread::sleep(Duration::from_millis(5).min(time_limit - elapsed));
    }
}

use super::Submission;
use crate::distances::Rng;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn limit(release: u64) -> Duration {
    Duration::from_secs(if cfg!(debug_assertions) {
        release * 2
    } else {
        release
    })
}

fn grid_input(grid: &[Vec<u8>], queries: &[(usize, usize)]) -> String {
    let mut input = format!("{} {}\n", grid.len(), grid[0].len());
    for row in grid {
        input.push_str(std::str::from_utf8(row).unwrap());
        input.push('\n');
    }
    input.push_str(&format!("{}\n", queries.len()));
    for (r, c) in queries {
        input.push_str(&format!("{} {}\n", r + 1, c + 1));
    }
    input
}

fn random_grid(rng: &mut Rng, h: usize, w: usize, q: usize) -> (Vec<Vec<u8>>, Vec<(usize, usize)>) {
    let grid = (0..h)
        .map(|_| (0..w).map(|_| b".#"[rng.next(2)]).collect())
        .collect();
    let queries = (0..q).map(|_| (rng.next(h), rng.next(w))).collect();
    (grid, queries)
}

fn check_grid(grid: &[Vec<u8>], queries: &[(usize, usize)], output: &str) {
    let expected = queries
        .iter()
        .map(|&(r, c)| char::from(grid[r][c]).to_string());
    assert!(output.split_whitespace().eq(expected), "{output}");
}

#[test]
fn scanner_grid_query() {
    let submission = Submission::compile("scanner_grid_query", &["scanner"]);
    submission.samples("scanner_grid_query", |_, _| {});

    let mut rng = Rng(0x5eed_0001);
    for _ in 0..100 {
        let (h, w, q) = (1 + rng.next(5), 1 + rng.next(5), 1 + rng.next(10));
        let (grid, queries) = random_grid(&mut rng, h, w, q);
        let input = grid_input(&grid, &queries);
        check_grid(&grid, &queries, &submission.run(&input, limit(2)));
    }

    let (grid, queries) = random_grid(&mut rng, 2000, 2000, 200_000);
    let input = grid_input(&grid, &queries);
    check_grid(&grid, &queries, &submission.run(&input, limit(2)));
}

fn sum_input(values: &[i64]) -> String {
    let body: Vec<String> = values.iter().map(i64::to_string).collect();
    format!("{}\n{}\n", values.len(), body.join(" "))
}

fn check_sum(values: &[i64], output: &str) {
    let expected: i128 = values.iter().map(|&v| i128::from(v)).sum();
    assert_eq!(output.trim(), expected.to_string());
}

#[test]
fn scanner_signed_sum() {
    let submission = Submission::compile("scanner_signed_sum", &["scanner"]);
    submission.samples("scanner_signed_sum", |_, _| {});

    let mut rng = Rng(0x5eed_0002);
    for _ in 0..100 {
        let n = 1 + rng.next(10);
        let values: Vec<i64> = (0..n)
            .map(|_| match rng.next(3) {
                0 => rng.next(21) as i64 - 10,
                1 => [i64::MIN, i64::MAX, 0, -1][rng.next(4)],
                _ => {
                    rng.next(1);
                    rng.0 as i64
                }
            })
            .collect();
        check_sum(&values, &submission.run(&sum_input(&values), limit(2)));
    }

    let n = 200_000;
    let random: Vec<i64> = (0..n)
        .map(|_| {
            rng.next(1);
            rng.0 as i64
        })
        .collect();
    for values in [vec![i64::MIN; n], vec![i64::MAX; n], random] {
        check_sum(&values, &submission.run(&sum_input(&values), limit(2)));
    }
}

/// 提出形のバイナリとパイプでつなぎ、`scanner_guess_number` のジャッジを務める。
/// ジャッジは答えを受け取るまで標準入力を閉じないので、提出側が EOF を待つと時間切れになる。
fn guess_number(submission: &Submission, n: u32, x: u32) {
    let mut child = Command::new(&submission.executable)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let (sender, receiver) = mpsc::channel();
    let judge = thread::spawn(move || {
        let result = (|| -> Result<(), String> {
            let mut reply = |text: &str| -> Result<(), String> {
                writeln!(stdin, "{text}")
                    .and_then(|()| stdin.flush())
                    .map_err(|err| err.to_string())
            };
            reply(&n.to_string())?;
            let mut queries = 0;
            loop {
                let mut line = String::new();
                if stdout.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
                    return Err("答えの前に出力が終わった".into());
                }
                let mut tokens = line.split_whitespace();
                let value = tokens
                    .next()
                    .zip(tokens.next().and_then(|t| t.parse::<u32>().ok()));
                match (value, tokens.next()) {
                    (Some(("?", m)), None) if (1..=n).contains(&m) => {
                        queries += 1;
                        if queries > 30 {
                            return Err("質問が 30 回を超えた".into());
                        }
                        reply(if x >= m { ">=" } else { "<" })?;
                    }
                    (Some(("!", answer)), None) => {
                        if answer != x {
                            return Err(format!("答え {answer} が誤り"));
                        }
                        let mut rest = String::new();
                        stdout.read_line(&mut rest).map_err(|err| err.to_string())?;
                        return if rest.is_empty() {
                            Ok(())
                        } else {
                            Err(format!("答えの後に出力がある: {rest:?}"))
                        };
                    }
                    _ => return Err(format!("不正な出力 {line:?}")),
                }
            }
        })();
        // 時間切れの後は受け手がいないので、送信の失敗は無視する。
        let _ = sender.send(result);
    });
    match receiver.recv_timeout(limit(2)) {
        Ok(result) => {
            if let Err(err) = result {
                child.kill().ok();
                child.wait().ok();
                panic!("N = {n}, x = {x}: {err}");
            }
        }
        Err(_) => {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("N = {n}, x = {x}: 時間制限を超過");
        }
    }
    judge.join().unwrap();
    let status = child.wait().unwrap();
    assert!(status.success(), "N = {n}, x = {x}: {status}");
}

#[test]
fn scanner_guess_number() {
    let submission = Submission::compile("scanner_guess_number", &["scanner", "binary_search"]);
    for (n, x) in [
        (1, 1),
        (2, 1),
        (2, 2),
        (10, 1),
        (10, 10),
        (1_000_000_000, 1),
        (1_000_000_000, 1_000_000_000),
        (1_000_000_000, 1 << 29),
    ] {
        guess_number(&submission, n, x);
    }
    let mut rng = Rng(0x5eed_0003);
    for _ in 0..50 {
        let n = 1 + rng.next(1_000_000_000) as u32;
        let x = 1 + rng.next(n as usize) as u32;
        guess_number(&submission, n, x);
    }
}

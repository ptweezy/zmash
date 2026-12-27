//! Runs a test's cases in several processes: the CPU features are a setting of the whole process, a crash only ends one of
//! them, and one that hangs can be stopped.
//!
//! - `SEED=n`: other random numbers (the default is 1)
//! - `WORK=x`: x times as many random cases, for long runs, or fewer, like 0.1
//! - `SHARE=3/11`: of each test only one of 11 cases, but at least one. With 0/11 to 10/11, each case gets its turn.
//! - `CASE=n`: only this case, in the test's own process. A failure prints the command for that.
//! - `PATIENCE=n`: after so many seconds, a check hangs (the default is 100).
//! - `FAIL_FAST=1`: stop everything after the first failure.
//! - `JOBS=n`: so many processes at a time. 0 = none, everything happens in the test's own process. The default is one for each
//!   core, or fewer if there is little memory.
//! - `SMALL=1`: as little work as in Miri, to see how much that is.
use super::check::Tester;
use super::rng::Rng;
use std::io::Write;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, MutexGuard};

fn number<T: std::str::FromStr>(name: &str) -> Option<T> {
    let v = std::env::var(name).ok()?;
    Some(v.parse().unwrap_or_else(|_| panic!("{name}={v} isn't a number")))
}
pub fn seed() -> u64 {
    number("SEED").unwrap_or(1)
}
fn work() -> f64 {
    number("WORK").unwrap_or(1.0)
}
/// Miri is about a thousand times slower, so it gets less work.
pub fn small() -> bool {
    cfg!(miri) || std::env::var_os("SMALL").is_some()
}
fn jobs() -> usize {
    static JOBS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let default = || {
        if small() {
            return 0;
        }
        // One needs up to 250 MB. If there isn't enough memory for one on each core, there are fewer.
        let fit = super::memory::available().map_or(usize::MAX, |bytes| (bytes / 250_000_000) as usize);
        std::thread::available_parallelism().map_or(1, |n| n.get()).min(fit).max(1)
    };
    *JOBS.get_or_init(|| number("JOBS").unwrap_or_else(default))
}

/// How often a random test does its work
pub fn times(count: u64) -> u64 {
    if small() { count.min(3) } else { ((count as f64 * work()) as u64).max(1) }
}

/// Runs `f` for `times(count)` cases with random numbers of their own.
pub fn random_cases<F: Fn(&mut Tester)>(count: u64, f: F) {
    all_cases::<F>(times(count), f)
}
/// Runs `f` for `count` cases that are always needed.
pub fn all_cases<F: Fn(&mut Tester)>(count: u64, f: F) {
    // With `dyn`, the compiler makes `run` once and not for each test.
    run(name_of::<F>(), count, &f as &dyn Fn(&mut Tester))
}

/// The path of the test function that a closure is in
fn name_of<F>() -> &'static str {
    let name = std::any::type_name::<F>().trim_end_matches("::{{closure}}");
    name.split_once("::").map_or(name, |n| n.1)
}

/// 3/11 in this variable stands for part 3 of 11. The first one is number 0.
fn part(name: &str) -> Option<(u64, u64)> {
    let v = std::env::var(name).ok()?;
    let numbers = v.split_once('/').and_then(|(k, parts)| Some((k.parse().ok()?, parts.parse().ok()?)));
    Some(numbers.filter(|n| n.1 != 0).unwrap_or_else(|| panic!("{name}={v} isn't a part like 3/11")))
}

/// Which of `count` cases belong to part `k`: of 11 that follow each other, one at a random place. Tests take the levels, the
/// formats and much else in turn, so with every 11th case, some would only ever get the same few of them.
pub fn share(count: u64, (k, parts): (u64, u64)) -> impl Fn(&u64) -> bool {
    let parts = parts.min(count.max(1));
    move |case| (case + k + Rng::for_case(0, "SHARE", case / parts).below(parts as usize) as u64).is_multiple_of(parts)
}

fn run<F: Fn(&mut Tester)>(name: &'static str, count: u64, f: F) {
    if let Some(case) = number("CASE") {
        return run_here(name, [case].into_iter(), &f);
    }
    let cases = (0..count).filter(share(count, part("SHARE").unwrap_or((0, 1))));
    if let Some((k, parts)) = part("ZMASH_PART") {
        watch(name);
        run_here(name, cases.skip(k as usize).step_by(parts as usize), &f);
        // The parent adds these up.
        println!("\nchecks: {}", CHECKS.load(Relaxed));
        return;
    }
    if jobs() == 0 {
        return run_here(name, cases, &f);
    }

    let cases = cases.count() as u64;
    // Tests take the levels in turn, and some of them take much longer than others. So the number of parts must not have a factor in
    // common with the number of levels, or a few parts would have all the work.
    let parts = (jobs().max(11) as u64..).find(|n| [2, 3, 5, 7].iter().all(|p| n % p != 0)).unwrap().min(cases);
    let results = std::thread::scope(|s| {
        let parts: Vec<_> = (0..parts).map(|k| s.spawn(move || run_part(name, k, parts))).collect();
        parts.into_iter().map(|p| p.join().unwrap()).collect::<Vec<_>>()
    });
    let errors: Vec<_> = results.iter().filter_map(|r| r.as_ref().err()).collect();
    if !errors.is_empty() {
        let shown: String = errors.iter().take(3).map(|e| format!("{e}\n")).collect();
        panic!("{} of {parts} parts have failed.\n{shown}", errors.len());
    }
    let (checks, seconds) = results.iter().flatten().fold((0, 0.0), |sum, r| (sum.0 + r.0, sum.1 + r.1));
    println!("{name}: {cases} cases, {checks} checks, {seconds:.1} s in all processes together");
}

/// Runs a part of the cases in a process of its own. Returns the number of checks and the seconds, or what went wrong.
fn run_part(name: &str, k: u64, parts: u64) -> Result<(u64, f64), String> {
    static FREE: Mutex<Option<usize>> = Mutex::new(None);
    static CHANGED: Condvar = Condvar::new();
    let program = program(); // This can fail. Later, the others would wait forever for the place that this part has taken.
    {
        let mut free = FREE.lock().unwrap();
        while *free.get_or_insert_with(jobs) == 0 {
            free = CHANGED.wait(free).unwrap();
        }
        *free.as_mut().unwrap() -= 1;
    }
    let start = std::time::Instant::now();
    let mut tries = 3;
    let output = loop {
        let output = Command::new(&program)
            .args([name, "--exact", "--include-ignored", "--nocapture", "--test-threads=1"])
            .env("ZMASH_PART", format!("{k}/{parts}"))
            .output();
        tries -= 1;
        // Haiku can't start every process if many start at once. That says nothing about the tests.
        if output.is_ok() || tries == 0 {
            break output;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    };
    let seconds = start.elapsed().as_secs_f64();
    *FREE.lock().unwrap().as_mut().unwrap() += 1;
    CHANGED.notify_one();

    let output = output.map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&output.stdout);
    if !output.status.success() {
        let text = if output.stderr.is_empty() { text } else { String::from_utf8_lossy(&output.stderr) };
        let e = format!("part {k} of {parts}: {}\n{}\n", output.status, text.trim());
        if std::env::var_os("FAIL_FAST").is_some() {
            // Not with eprintln!, whose output the test framework keeps back until the test ends
            let _ = writeln!(std::io::stderr(), "{name} failed, {e}");
            std::process::exit(101);
        }
        return Err(e);
    }
    let checks = text.lines().find_map(|l| l.strip_prefix("checks: ")?.parse().ok());
    checks.map(|n| (n, seconds)).ok_or_else(|| format!("there is no test {name}, says part {k}:\n{text}"))
}

/// The path of this program. OpenBSD has only had a function for that for a short time, and Rust uses it since version 1.101. So
/// there, it is what the program was called with.
pub fn program() -> std::path::PathBuf {
    if cfg!(target_os = "openbsd") {
        std::env::args_os().next().unwrap().into()
    } else {
        std::env::current_exe().unwrap()
    }
}

/// Only one test at a time: some change the CPU features, and one counts the memory in use, while what others had could wait for the
/// next compressor. So every test needs this that uses the library in the test's own process. (After a failure, the others go on.)
pub fn alone() -> MutexGuard<'static, ()> {
    static ALONE: Mutex<()> = Mutex::new(());
    ALONE.lock().unwrap_or_else(|e| e.into_inner())
}

fn run_here<F: Fn(&mut Tester)>(name: &'static str, cases: impl Iterator<Item = u64>, f: &F) {
    let _alone = alone();
    super::check::report_crashes();
    let start = (jobs() == 0).then(std::time::Instant::now);
    let mut t = Tester::new(name);
    for case in cases {
        t.begin(case, Rng::for_case(seed(), name, case));
        f(&mut t);
        t.finish();
    }
    if let Some(start) = start {
        // In all tests up to now, for scripts that want to know whether anything has been checked
        println!("\nchecks: {}", CHECKS.load(Relaxed));
        println!("{name}: {:.1} s", start.elapsed().as_secs_f64());
    }
}

/// Counts what has been checked, and shows that something still happens.
pub static CHECKS: AtomicUsize = AtomicUsize::new(0);

/// Ends the process if a check takes far too long, or if nobody waits for the result any more.
fn watch(name: &str) {
    // One check of a big stream takes seconds, and far longer on a busy machine.
    let patience: u64 = number("PATIENCE").unwrap_or(100) * if name.starts_with("big") { 10 } else { 1 };
    #[cfg(unix)]
    let orphan = {
        let parent = std::os::unix::process::parent_id();
        move || std::os::unix::process::parent_id() != parent
    };
    #[cfg(not(unix))]
    let orphan = || false;
    // Without threads, as in WebAssembly, nobody watches.
    let _ = std::thread::Builder::new().spawn(move || {
        let (mut last, mut since) = (0, 0);
        loop {
            std::thread::sleep(std::time::Duration::from_millis(200));
            if orphan() {
                std::process::exit(1);
            }
            let now = CHECKS.load(Relaxed);
            since = if now == last { since + 1 } else { 0 };
            last = now;
            if since == 5 * patience {
                super::check::crashed(&format!("nothing has happened for {patience} seconds"));
            }
        }
    });
}

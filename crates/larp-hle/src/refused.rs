//! Runs a test where Windows refuses each new thread, as it does when the PC
//! is out of commit memory.

use std::process::Command;

/// Runs `test` (its `module_path!()` and name) again in a process of its own.
/// Threads there ask for more stack than there are addresses. True in that
/// process, false in the first one, once the other has passed.
pub(crate) fn in_child(test: &str) -> bool {
    const CHILD: &str = "CIDER_TEST_THREADS_REFUSED";
    if std::env::var_os(CHILD).is_some() {
        assert!(std::thread::Builder::new().spawn(|| {}).is_err(), "threads still start");
        return true;
    }
    let test = test.split_once("::").unwrap().1;
    let result = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .env("RUST_MIN_STACK", (1u64 << 46).to_string())
        .output()
        .unwrap();
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"), "{result:?}");
    false
}

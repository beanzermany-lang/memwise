//! `cargo run --example snapshot` prints the apps memwise sees on this machine.
use memwise_lib::group::{Os, group};
use memwise_lib::monitor::Monitor;

fn main() {
    let mut m = Monitor::new().expect("system info");
    m.refresh();
    std::thread::sleep(std::time::Duration::from_millis(500));
    let (machine, procs) = m.refresh();
    println!(
        "memory {:.1}/{:.1} GB, cpu {:.0}% on {} cores, {} processes",
        machine.used_memory as f64 / 1e9,
        machine.total_memory as f64 / 1e9,
        machine.cpu_usage,
        machine.cpu_count,
        machine.process_count
    );
    for a in group(&procs, Os::current()).iter().take(12) {
        println!(
            "{:>8.1} MB {:>6.1}% {:>3} procs  {}  [{}]",
            a.memory as f64 / 1e6,
            a.cpu,
            a.processes.len(),
            a.name,
            a.key
        );
    }
}

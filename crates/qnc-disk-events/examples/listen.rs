//! Prints when the system says the disks changed (`listen <seconds>`).
fn main() {
    let seconds = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(10);
    let events = qnc_disk_events::DiskEvents::listen().expect("listening");
    let start = std::time::Instant::now();
    while start.elapsed().as_secs() < seconds {
        if events.changed() {
            println!("changed after {} ms", start.elapsed().as_millis());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

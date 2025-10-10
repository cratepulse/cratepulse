use cratepulse::{Client, Event, EventType};

fn main() {
    println!("cratepulse basic usage example\n");

    // Create a client
    let client = Client::new("demo-project");
    println!("Created client for project: {}", client.project_id());

    // Track a build start event
    let build_start = Event::new(EventType::BuildStart)
        .with_metadata("target", "x86_64-unknown-linux-gnu")
        .with_metadata("profile", "release");
    
    println!("\nTracking build start...");
    client.track(build_start);

    // Simulate some work
    std::thread::sleep(std::time::Duration::from_millis(100));

    // Track a build completion
    let build_complete = Event::new(EventType::BuildComplete)
        .with_metadata("duration_ms", "2341")
        .with_metadata("status", "success")
        .with_metadata("artifacts", "target/release/myapp");
    
    println!("Tracking build completion...");
    client.track(build_complete);

    // Track a test run
    let test_event = Event::new(EventType::TestRun)
        .with_metadata("passed", "42")
        .with_metadata("failed", "0")
        .with_metadata("duration_ms", "567");
    
    println!("Tracking test run...");
    client.track(test_event);

    // Track a custom event
    let custom = Event::new(EventType::Custom("dependency_update".to_string()))
        .with_metadata("package", "tokio")
        .with_metadata("old_version", "1.35.0")
        .with_metadata("new_version", "1.36.0");
    
    println!("Tracking custom event...");
    client.track(custom);

    println!("\n✓ All events tracked successfully!");
}
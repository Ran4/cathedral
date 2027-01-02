//! What is kept in mind of an evening at the Hungry Ox, and Bertran by his casks.
use super::*;

#[test]
fn probe_bertran() {
    let mut city = before_the_bell(FAR_CORNER);
    let (mut last, mut wanted, mut served) = (Vec3::new(0.0, 0.0, 0.0), 0, 0);
    let mut queue = 0;
    while evening::hours(time(&city)).is_some() {
        for message in city.step(Vec::new()) {
            if let EngineMessage::Diagnostic(line) = message {
                if line.contains("Bertran") {
                    println!("{:5.2} {line}", evening::hours(time(&city)).unwrap_or(9.0));
                }
            }
        }
        let at = city.position_of("g5brt");
        let pot = city.engine.round().stalls().iter().find(|s| s.site == "The Hungry Ox").unwrap();
        if pot.queue.len() > queue { served += 1; println!("{:5.2} queue {:?}", evening::hours(time(&city)).unwrap_or(9.0), pot.queue); }
        queue = pot.queue.len();
        if queue > 0 { wanted += 1 }
        if at.distance(last) > 4.0 {
            println!("{:5.2} at {:.1} {:.1}", evening::hours(time(&city)).unwrap_or(9.0), at.x, at.z);
            last = at;
        }
    }
    println!("queued {served} times, {wanted} polls of a queue");
}

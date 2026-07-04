use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let m = Arc::new(Mutex::new(0));
    let mut handlers = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&m);
        let handler = thread::spawn(move || {
            let mut n = counter.lock().unwrap();
            *n += 1;
        });
        handlers.push(handler);
    }

    for h in handlers {
        h.join().unwrap();
    }

    println!("Result: {}", *m.lock().unwrap());
}

use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hello from thread 1: {}", i);
            thread::sleep(Duration::from_millis(100));
        }
    });
    handle.join().unwrap();

    for i in 1..5 {
        println!("hello from thread main: {}", i);
        thread::sleep(Duration::from_millis(100));
    }
}

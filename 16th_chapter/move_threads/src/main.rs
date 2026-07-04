use std::thread;

fn main() {
    let v = vec![1, 2, 3];

    let handler = thread::spawn(move || {
        println!("here is v: {v:?}");
    });

    handler.join().unwrap();
}

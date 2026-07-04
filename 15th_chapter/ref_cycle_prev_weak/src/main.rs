use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 1,
        children: RefCell::new(vec![Rc::clone(&leaf)]),
        parent: RefCell::new(Weak::new()),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    println!(
        "branch -> child: {:?} -> {:?}",
        branch.value,
        branch.children.borrow_mut().get(0).unwrap().value
    );

    println!(
        "branch <- child: {:?} <- {:?}",
        leaf.parent.borrow().upgrade().unwrap().value,
        leaf.value
    );

    println!("{:?}", branch.children);
    println!("{:?}", leaf);
}

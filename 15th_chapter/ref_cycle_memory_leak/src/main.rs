use std::cell::RefCell;
use std::rc::Rc;
use crate::List::{Cons, Nil};

#[derive(Debug)]
enum List {
    Cons(i32, RefCell<Rc<List>>),
    Nil,
}

impl List {
    fn tail(&self) -> Option<&RefCell<Rc<List>>> {
        match self {
            Cons(_, list) => Some(list),
            Nil => None,
        }
    }
}

fn main() {
    let a = Rc::new(Cons(3, RefCell::new(Rc::new(Nil)))); 

    println!("Initial a rc count: {:?}", Rc::strong_count(&a));
    println!("next item: {:?}", a.tail());

    let b = Rc::new(Cons(4, RefCell::new(Rc::clone(&a))));
    
    println!("new a rc count: {:?}", Rc::strong_count(&a));
    println!("Initial b rc count: {:?}", Rc::strong_count(&b));
    println!("next item: {:?}", a.tail());

    if let Some(link) = a.tail() {
        *link.borrow_mut() = Rc::clone(&b);
    }


    println!("new new a rc count: {:?}", Rc::strong_count(&a));
    println!("new new b rc count: {:?}", Rc::strong_count(&b));

    println!("new item: {:?}", a.tail());
}


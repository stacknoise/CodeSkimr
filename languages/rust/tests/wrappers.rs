use std::rc::Rc;
use std::sync::Arc;

pub struct Inner {
    pub count: u32,
}

impl Inner {
    pub fn bump(&self) -> u32 {
        self.count + 1
    }
}

pub struct Holder {
    boxed: Box<Inner>,
    shared: Arc<Inner>,
    counted: Rc<Inner>,
    borrowed: &'static Inner,
    exclusive: &'static mut Inner,
    maybe: Option<Inner>,
    cell: Rc<std::cell::RefCell<Inner>>,
}

impl Holder {
    pub fn total(&self) -> u32 {
        self.boxed.bump() + self.shared.bump() + self.counted.bump() + self.borrowed.bump() + self.exclusive.bump()
    }
}

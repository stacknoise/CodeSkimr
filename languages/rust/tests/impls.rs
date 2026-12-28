//! Sample for `impl` blocks: their members belong to the type the block names (ADR 0039).

use std::fmt;

// An impl before the type is declared still belongs to the type; the type comes later.
impl Early {
    fn first(&self) -> u8 {
        0
    }
}

pub struct Early;

pub enum Mode {
    Fast,
    Slow,
}

impl Mode {
    fn hidden(&self) -> bool {
        matches!(self, Mode::Fast)
    }

    pub fn shown(&self) -> bool {
        !self.hidden()
    }
}

pub struct Holder<T> {
    item: T,
}

impl<T> Holder<T> {
    pub fn get(&self) -> &T {
        &self.item
    }
}

impl<T: fmt::Debug> fmt::Debug for Holder<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.item)
    }
}

// Two blocks of one type with methods of the same name do not collide with other types.
impl Early {
    fn second(&self) -> u8 {
        1
    }
}

mod inner {
    // A path in the head (`super::Early`) gives no container: the method stays with this module.
    impl super::Early {
        pub fn elsewhere(&self) -> u8 {
            2
        }
    }

    impl Local {
        pub fn near(&self) -> u8 {
            3
        }
    }

    pub struct Local;
}

// A reference to a type belongs to the type as well (ADR 0310), also next to the impl for the type
// itself that has a method of the same name.
impl fmt::Display for Early {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "early")
    }
}

impl fmt::Display for &Early {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "early ref")
    }
}

pub trait Visit {
    type Error;
    fn visit_any(self);
}

// The associated type of such an impl belongs to the type too: `Holder::Error` (ADR 0310).
impl<'a, T> Visit for &'a mut Holder<T> {
    type Error = u8;
    fn visit_any(self) {}
}

// A head that is neither a plain type nor a reference to one has no container; its members stay
// with the module.
impl Visit for [u8] {
    fn visit_any(self) {}
}

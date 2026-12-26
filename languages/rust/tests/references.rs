//! Sample for the reference query of the Rust pack.

use std::collections::{BTreeMap, hash_map::Entry};
use std::fmt as format;
use crate::model::Cart;

pub trait Priced: Sized + Named<u8> {
    fn price(&self) -> u32;
}

pub struct Order {
    items: Vec<Item>,
    owner: Option<Owner>,
    cart: &'static Cart,
    total: u32,
}

impl Priced for Order {
    fn price(&self) -> u32 {
        self.total
    }
}

impl<T: Bound> Wrapper<T> for Order where T: Other {}

impl Order {
    pub fn find(&mut self, key: &str, fallback: Item) -> Result<Item, crate::Err> {
        helper(key);
        self.total += 1;
        self.total = self.total + OFFSET;
        let copy = fallback;
        let created: Item = Item::new();
        let (left, right) = pair();
        let made = Item::default();
        let literal = Item { id: 1 };
        let total = compute::<u32>(self.total);
        self.cart.add(created);
        Self::build(copy);
        Item::<u8>::create();
        crate::util::log(left);
        let style = Style::Plain;
        let both = left + right;
        for entry in self.items.iter() {
            entry.touch();
        }
        if let Some(found) = made.lookup() {
            found.run();
        }
        let sum = |value: u32| value + total;
        match style {
            Style::Plain => Ok(copy),
            _ => Err(literal.into()),
        }
    }
}

pub struct Pair {
    pub left: u32,
    pub right: u32,
}

impl Pair {
    pub fn build(left: u32, right: u32) -> Self {
        // `Self { left }` names the field, a bare `right` here is the parameter.
        let pair = Self { left, right: right + 1 };
        let other = Pair { right };
        pair
    }
}

fn bindings(input: Option<(u32, Item)>, queue: &mut Vec<u32>) {
    match input {
        Some((helper, Item { id, .. })) => use_all(helper, id),
        Some(_) | None => (),
    }
    while let Some(compute) = queue.pop() {
        use_all(compute, 0);
    }
    if let [first, .., last] = queue.as_slice() {
        use_all(*first, *last);
    }
    let Some(pair) = input else { return };
    let Item { id: ref helper, .. } = pair.1;
    let _ = helper;
    let _ = OFFSET;
    if let &OFFSET = &first_value(queue) {}
}

fn variants(id: u32) -> Outer {
    let shape = Shape::Circle { radius: id };
    Outer { inner: Pair { left: id, right: 1 }, shape }
}

fn in_macros(holder: Holder) {
    println!("{}", plain_in_macro(1));
    let list = vec![in_vec(), holder.method_in_vec(2), Util::assoc_in_vec(3), Style::Plain];
    let rows = params![holder.name, nested_helper(inner_call(4))];
    log!(self.own_in_macro(5), shown!(not_a_call));
}

macro_rules! generated {
    ($name:ident) => {
        fn declared_in_template(&self) -> u32 {
            called_in_template(1)
        }
        pub const fn visible_in_template(self) -> u32 {
            0
        }
    };
}

fn shadowing() -> u32 {
    let shadowed = shadowed();
    shadowed + 1
}

#[derive(Deserialize)]
struct Config {
    #[serde(default = "fallback_name", rename = "other")]
    name: String,
}

enum Mode {
    Fast,
    Slow(u8),
}

impl Mode {
    fn rank(&self) -> u8 {
        match self {
            Mode::Fast => 0,
            Self::Slow(level) => *level,
        }
    }

    fn pair(first: &Mode, second: &Mode) -> bool {
        matches!((first, second), (Mode::Fast, Mode::Slow(_)))
    }

    fn make() -> Self {
        Self::Fast
    }
}

enum Shape {
    Dot,
    Line(u8),
    Area { width: u8 },
}

fn shape_kinds(shape: &Shape, other: &Shape) -> u8 {
    match (shape, other) {
        (Shape::Dot, Shape::Dot) => 0,
        (Shape::Line(_) | Shape::Dot, _) => 1,
        (Shape::Area { width }, _) => *width,
    }
}

struct Inner {
    count: u8,
}

struct Outer {
    inner: Inner,
}

impl Outer {
    fn total(&self, other: &Outer) -> u8 {
        self.inner.count + other.inner.count
    }
}

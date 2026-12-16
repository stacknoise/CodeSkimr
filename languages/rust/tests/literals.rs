// Fixture for the literal counts (ADR 0058, R-06). The expected values are in
// crates/adapters/parsing/tests/rust_metrics.rs.

const FIELD: u32 = 42;

fn clean(items: &[u32]) -> u32 {
    let mut total = 0;
    for item in items {
        total += 1u32 + item + 0_usize as u32;
    }
    total + items[0] + 1
}

fn floats() -> f64 {
    0.0 + 1.0f64 + 2.5
}

fn numbers() -> u64 {
    42 + 0x10 + 0b11 + 7u64 + 0 + 1
}

fn strings(name: &str, count: u32) -> String {
    let label = "x".to_owned() + &'y'.to_string();
    format!("{name}{count}{label}tail")
}

fn blank() -> String {
    let none = "";
    none.to_owned() + ""
}

fn joined(a: &str, b: u32) -> String {
    format!("{a}{b}") + &format!("{a}: {}", b) + &format!("{a}-{b}%") + &format!("{{{a}}}")
}

fn local() -> u32 {
    const LIMIT: u32 = 99;
    static NAME: &str = "fixed";
    LIMIT + 2 * 50 + NAME.len() as u32 + 7
}

#[allow(clippy::needless_return)]
fn attributes(flag: bool) -> bool {
    #[cfg(feature = "extra")]
    let extra = flag;
    #[cfg(not(feature = "extra"))]
    let extra = !flag;
    extra && true && false
}

fn tuple(pair: (u32, u32)) -> u32 {
    pair.0 + pair.1 + pair.2
}

fn closure() -> u32 {
    let task = |x: u32| x + 5;
    task(FIELD)
}

fn raw() -> usize {
    r"raw".len() + b"bytes".len()
}

fn build() -> bool {
    cfg!(target_os = "macos") || env!("CARGO_PKG_VERSION").is_empty()
}

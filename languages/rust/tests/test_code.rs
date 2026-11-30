pub fn production() {}

#[test]
fn single_test() {}

#[cfg(test)]
fn helper() {}

#[cfg(test)]
mod tests {
    fn inside() {}

    #[test]
    fn nested() {}
}

#[cfg(all(test, unix))]
fn unix_helper() {}

#[cfg(not(test))]
fn only_in_production() {}

#[cfg_attr(test, derive(Debug))]
pub struct Plain;

#[tokio::test]
async fn async_test() {}

#[cfg(feature = "test")]
fn feature_named_test() {}

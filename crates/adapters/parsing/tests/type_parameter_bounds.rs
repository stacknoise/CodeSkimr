//! A receiver whose declared type is a type parameter counts through its constraint (ADR 0243).

#[cfg(test)]
mod common;
#[cfg(test)]
#[path = "common/inline.rs"]
mod inline;

#[cfg(test)]
mod tests {
    use super::inline::facts_of;
    use codeskimr_application::ports::Receiver;
    use codeskimr_domain::ReferenceKind;

    /// The receivers of the calls of `area` in `source`, in the order of the calls.
    fn receivers(language: &str, file: &str, source: &str) -> Vec<String> {
        let facts = facts_of(language, file, source);
        facts
            .pending
            .iter()
            .filter(|pending| {
                pending.kind == ReferenceKind::Call && pending.target.as_str() == "area"
            })
            .map(|pending| match &pending.receiver {
                Some(Receiver::Typed(name)) => name.to_string(),
                Some(Receiver::Unknown) => "?".to_owned(),
                _ => String::new(),
            })
            .collect()
    }

    #[test]
    fn a_java_type_parameter_counts_through_its_bound() {
        let source = "class Painter<T extends Shape> {\n  T held;\n  double cost(T item) { return item.area(); }\n  \
            <U extends Shape & Plain> double two(U item) { return item.area(); }\n  \
            <V> double open(V item) { return item.area(); }\n  \
            <W extends Repo<W>> double generic(W item) { return item.area(); }\n}\n";
        assert_eq!(
            receivers("java", "Painter.java", source),
            ["Shape", "?", "V", "Repo"]
        );
    }

    #[test]
    fn a_rust_type_parameter_counts_through_its_trait_bound() {
        let source = "fn cost<T: Shape>(item: T) -> f64 { item.area() }\n\
            fn two<T: Shape + Plain>(item: T) -> f64 { item.area() }\n\
            fn clause<T>(item: T) -> f64 where T: Shape { item.area() }\n\
            fn open<T>(item: T) -> f64 { item.area() }\n\
            struct Painter<T> { held: T }\n\
            impl<T: Shape> Painter<T> { fn cost(&self, item: T) -> f64 { item.area() } }\n";
        assert_eq!(
            receivers("rust", "lib.rs", source),
            ["Shape", "?", "Shape", "T", "Shape"]
        );
    }

    #[test]
    fn a_typescript_type_parameter_counts_through_its_constraint() {
        let source = "function cost<T extends Shape>(item: T) { return item.area(); }\n\
            function both<T extends Shape & Plain>(item: T) { return item.area(); }\n\
            function open<T>(item: T) { return item.area(); }\n\
            class Painter<T extends Shape> { cost(item: T) { return item.area(); } }\n";
        assert_eq!(
            receivers("typescript", "painter.ts", source),
            ["Shape", "?", "T", "Shape"]
        );
    }
}
